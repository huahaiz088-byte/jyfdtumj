/*!
 * EasyClick 项目热更新系统 - 服务器端 [RUST重构优化版]
 *
 * @author 老鬼 <1156346325@qq.com>
 * @version 2.0.0 [RUST重构版]
 * @license MIT
 * @copyright (c) 2025 EasyClick Team
 * @description 主程序入口 - 负责初始化并启动HTTP服务
 * @repository https://gitee.com/Mr_laogui/EasyClickupdateIecRust
 *
 * 本项目遵循MIT开源协议，您可以自由使用、修改和分发本代码，但请保留上述版权信息。
 */

use crate::utils;
use std::fs;
use std::io::Read;

use super::UploadError;

impl From<ProjectConfigError> for UploadError {
    fn from(_e: ProjectConfigError) -> Self {
        UploadError::StorageFull
    }
}
use crate::storage::file::FileStorage;
use crate::storage::upload::validator::UploadParams;
use crate::storage::{
    comparator::{compare_versions, UpdateScenario, VersionChange},
    meta::project::ProjectConfigError,
    meta::{ProjectConfig, VersionMeta},
};
use serde::Serialize;
use std::path::Path;
use utils::url::generate_version_url;

#[derive(Debug, Serialize)]
pub struct ProcessResult {
    pub message: String,      // 包含详细版本变更过程的上传结果消息
    pub md5: String,          // 文件哈希值
    pub download_url: String, // 下载URL
    pub version: String,      // 当前版本号
}

/// 处理文件上传核心逻辑
pub fn process_upload(
    request: &actix_web::HttpRequest,
    params: &UploadParams,
    file_content: &[u8],
    projects_dir: &Path, // 使用初始化后的缓存路径
) -> Result<ProcessResult, UploadError> {
    let base_dir = projects_dir;
    let base_url = utils::url::get_base_url(request);
    let project = &params.project_name;
    let version = &params.version;

    let storage_path = projects_dir.join(project);

    let is_first_upload = !ProjectConfig::exists(project, base_dir)?;
    let current_running_version = if is_first_upload {
        "无".to_string()
    } else {
        let config = ProjectConfig::load(project, base_dir)?;
        config
            .versions
            .iter()
            .find(|v| v.active)
            .map(|v| v.version.clone())
            .unwrap_or_else(|| {
                log::warn!("No active version found, using current_version as fallback");
                config.current_version.clone()
            })
    };

    let file_hash = format!("{:x}", md5::compute(file_content));

    if !is_first_upload {
        let config = ProjectConfig::load(project, base_dir)?;
        if config.versions.len() >= ProjectConfig::MAX_VERSIONS {
            return Err(UploadError::TooManyVersions(
                config.versions.len(),
                ProjectConfig::MAX_VERSIONS,
            ));
        }
    }

    let file_name = format!("{}.iec", version);
    let file_path = storage_path.join(&file_name);
    let temp_path = storage_path.join(format!("{}.tmp", file_name));

    FileStorage::save_file(&temp_path, file_content).map_err(|_| UploadError::StorageFull)?;

    fs::rename(&temp_path, &file_path).map_err(|e| {
        let _ = fs::remove_file(&temp_path);
        log::error!(
            "文件重命名失败: {} (temp: {}, dest: {})",
            e,
            temp_path.display(),
            file_path.display()
        );
        UploadError::FileRenameFailed(e.to_string())
    })?;

    let stored_hash = {
        use std::io::Write;
        let mut hasher = md5::Context::new();
        let mut file = std::fs::File::open(&file_path).map_err(|_| UploadError::StorageFull)?;
        let mut buffer = [0; 8192]; // 8KB缓冲区

        loop {
            let n = file
                .read(&mut buffer)
                .map_err(|_| UploadError::StorageFull)?;
            if n == 0 {
                break;
            }
            hasher.write_all(&buffer[..n])?;
        }

        format!("{:x}", hasher.compute())
    };
    if stored_hash != file_hash {
        return Err(UploadError::InvalidHash);
    }

    if !is_first_upload && !params.confirm_replace {
        return Err(UploadError::VersionChangeRequiresConfirmation);
    }

    let meta = VersionMeta {
        version: version.to_string(),
        build_id: version.to_string(),
        uploads: vec![],
        active: true, // 默认启用新版本
        upload_time: chrono::Local::now().timestamp(),
        upload_time_rfc3339: chrono::Local::now().to_rfc3339(),
        file_hash: file_hash.clone(),
        file_path: file_path.to_string_lossy().into_owned(),
        dialog: params.dialog.to_string(),
        msg: params.msg.clone().unwrap_or_default(),
        force: params.force,
        timeout: params.timeout as u64,
    };

    // 首次上传初始化项目配置(默认启用)
    if is_first_upload {
        // 解析项目类型，默认为android
        let project_type = params.project_type.as_ref()
            .and_then(|t| {
                match t.to_lowercase().as_str() {
                    "ios" => Some(crate::storage::meta::project::ProjectType::Ios),
                    _ => Some(crate::storage::meta::project::ProjectType::Android),
                }
            })
            .unwrap_or_default();

        // 检查是否存在相同项目名的项目
        let config_files = std::fs::read_dir(base_dir)
            .map_err(|e| {
                log::error!("无法读取项目目录: {}", e);
                UploadError::StorageFull
            })?;

        for entry in config_files.flatten() {
            if let Some(file_name) = entry.file_name().to_str() {
                if file_name.starts_with(&format!("{}.", project)) && file_name.ends_with(".json") {
                    // 项目已存在，检查是否为首次上传（此时不应发生）
                    if is_first_upload {
                        return Err(UploadError::ProjectExists(project.to_string()));
                    }
                }
            }
        }

        // 检查是否存在不同类型但相同项目名的项目
        let existing_config_path = base_dir.join(format!("{}.json", project));
        if existing_config_path.exists() {
            return Err(UploadError::ProjectExists(format!(
                "项目 '{}' 已存在，Android和iOS项目不能使用相同的名称",
                project
            )));
        }

        let mut settings = crate::storage::meta::project::ProjectSettings::default();
        settings.project_type = project_type;

        let config = ProjectConfig {
            name: project.to_string(),
            enabled: true,
            first_upload_time: chrono::Local::now().timestamp().to_string(),
            current_version: version.to_string(),
            versions: vec![meta],
            settings,
        };
        config.save(base_dir)?;
    } else {
        // 非首次上传更新当前版本
        let mut config = ProjectConfig::load(project, base_dir)?;

        // 验证项目类型是否匹配
        let upload_type = params.project_type.as_ref()
            .and_then(|t| {
                match t.to_lowercase().as_str() {
                    "ios" => Some(crate::storage::meta::project::ProjectType::Ios),
                    _ => Some(crate::storage::meta::project::ProjectType::Android),
                }
            })
            .unwrap_or_default();

        if config.settings.project_type != upload_type {
            return Err(UploadError::ProjectTypeMismatch {
                existing: format!("{:?}", config.settings.project_type),
                upload: format!("{:?}", upload_type),
            });
        }

        let existing_index = config.versions.iter().position(|v| v.version == *version);

        for v in &mut config.versions {
            v.active = false;
        }

        if let Some(idx) = existing_index {
            config.versions[idx] = meta;
        } else {
            config.versions.push(meta);
        }

        config.current_version = version.to_string();
        config.save(base_dir)?;
    }

    let version_change = if !is_first_upload {
        compare_versions(
            version,
            &current_running_version,
            UpdateScenario::UploadUpdate,
        )
    } else {
        VersionChange::Same
    };

    let _config = if !is_first_upload {
        ProjectConfig::load(project, base_dir)?
    } else {
        ProjectConfig {
            name: project.to_string(),
            enabled: true,
            first_upload_time: chrono::Local::now().timestamp().to_string(),
            current_version: version.to_string(),
            versions: vec![],
            settings: Default::default(),
        }
    };

    let is_downgrade = version_change == VersionChange::Downgrade;

    Ok(ProcessResult {
        message: if is_first_upload {
            format!(
                "文件上传成功: {}
版本: {}",
                project, version
            )
        } else {
            match version_change {
                VersionChange::Same => format!(
                    "🔄 版本相同: {} (当前运行版本: {})",
                    version, current_running_version
                ),
                _ => {
                    let change_icon = if is_downgrade { "⚠️" } else { "🟢" };
                    format!(
                        "{}版本{}：从v{}到v{}",
                        change_icon,
                        if is_downgrade { "降级" } else { "更新" },
                        current_running_version,
                        version
                    )
                }
            }
        },
        md5: file_hash.clone(),
        download_url: generate_version_url(&base_url, project, version),
        version: version.to_string(),
    })
}
