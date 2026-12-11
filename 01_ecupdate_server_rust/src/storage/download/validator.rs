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

use super::DownloadError;
use crate::server::AppState;
use actix_web::web::Data;
use std::path::PathBuf;

pub struct DownloadValidation {
    pub file_path: String,
    pub expected_md5: Option<String>,
    pub projects_dir: std::path::PathBuf,
}

pub async fn validate_download(
    project: &str,
    file_name: &str,
    data: &Data<AppState>,
) -> Result<DownloadValidation, DownloadError> {
    // 使用规范化的缓存路径
    let projects_base_dir = &data.projects_dir;

    if !projects_base_dir.exists() {
        return Err(DownloadError::ProjectNotFound);
    }

    // 2. 构建配置文件路径
    let config_file = projects_base_dir.join(format!("{}.json", project));

    let config_content = tokio::fs::read_to_string(&config_file)
        .await
        .map_err(|_e| DownloadError::ProjectNotFound)?;

    let config: serde_json::Value =
        serde_json::from_str(&config_content).map_err(|_e| DownloadError::InvalidProjectData)?;

    // 检查项目是否启用
    if !config["enabled"].as_bool().unwrap_or(true) {
        return Err(DownloadError::ProjectDisabled);
    }

    // 根据文件名查找对应版本
    let target_version = if file_name.starts_with("v") && file_name.ends_with(".iec") {
        // 版本化下载请求 (格式: v1.0.0.iec)
        let version = file_name.trim_start_matches("v").trim_end_matches(".iec");
        config["versions"]
            .as_array()
            .and_then(|vers| vers.iter().find(|v| v["version"].as_str() == Some(version)))
            .ok_or_else(|| DownloadError::VersionNotFound)?
    } else {
        // 普通文件下载请求 - 返回激活版本
        config["versions"]
            .as_array()
            .and_then(|vers| vers.iter().find(|v| v["active"].as_bool() == Some(true)))
            .ok_or_else(|| DownloadError::VersionNotFound)?
    };

    let file_path_str = target_version["file_path"]
        .as_str()
        .ok_or_else(|| DownloadError::InvalidProjectData)?;

    // 处理Windows原生路径格式
    let file_path = if file_path_str.starts_with(r"\\?\") {
        PathBuf::from(&file_path_str[4..])
    } else {
        PathBuf::from(file_path_str)
    };

    if !file_path.exists() {
        if let Ok(entries) = std::fs::read_dir(projects_base_dir) {
            for entry in entries.flatten() {
                println!("- {}", entry.path().display());
            }
        }
        return Err(DownloadError::NotFound);
    }
    let expected_md5 = target_version["md5"].as_str().map(|s| s.to_string());

    Ok(DownloadValidation {
        file_path: file_path.to_string_lossy().to_string(),
        expected_md5,
        projects_dir: projects_base_dir.to_path_buf(),
    })
}
