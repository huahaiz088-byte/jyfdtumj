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

use super::{UpdateNotification, UpdateResult};
use crate::storage::comparator::{UpdateScenario, VersionChange};
use crate::storage::meta::ProjectConfig;
use crate::utils::url::{generate_version_url, get_base_url};
use std::path::Path;

/// 检查版本更新
pub fn check_update(
    request: &actix_web::HttpRequest,
    project: &str,
    current_version: &str,
    base_dir: &Path,
) -> UpdateResult {
    let base_url = get_base_url(request);
    // 1. 验证项目状态
    // 基准目录检查
    let config = match ProjectConfig::load(project, base_dir) {
        Ok(c) => c,
        Err(_e) => {
            return UpdateResult::InvalidInput(format!("项目 {} 不存在或配置无效", project));
        }
    };

    if !config.enabled {
        return UpdateResult::ProjectDisabled;
    }

    let active_version = match config.versions.iter().find(|v| v.active) {
        Some(v) => v.clone(),
        None => return UpdateResult::InvalidInput("没有激活的版本".to_string()),
    };

    let change = crate::storage::compare_versions(
        current_version,
        &active_version.version,
        UpdateScenario::RequestUpdate,
    );

    match change {
        VersionChange::Same => UpdateResult::SameVersion,
        VersionChange::Invalid => UpdateResult::InvalidInput("版本格式无效".to_string()),
        _ => {
            let version = active_version.version.clone();
            let version_ref = version.clone();
            let file_name = Path::new(&active_version.file_path)
                .file_name()
                .and_then(|n| n.to_str())
                .unwrap_or(&version_ref);

            // 两个平台都返回 download_timeout 字段
            let download_timeout = Some(active_version.timeout);
            let timeout = None;

            UpdateResult::NeedUpdate(UpdateNotification {
                download_url: generate_version_url(&base_url, project, file_name),
                version: version,
                dialog: active_version.dialog.parse().unwrap_or(false),
                msg: format_update_message(
                    change,
                    current_version,
                    &version_ref,
                    &active_version.msg,
                ),
                force: active_version.force,
                md5: active_version.file_hash,
                timeout,
                download_timeout,
            })
        }
    }
}

fn format_update_message(
    change: VersionChange,
    current_version: &str,
    target_version: &str,
    notes: &str,
) -> String {
    match change {
        VersionChange::Downgrade => format!(
            "⚠️ 降级警告（降级风险）\n\
            当前版本: {}\n\
            远程版本: {}\n\n\
            变更内容:\n{}",
            current_version, target_version, notes
        ),
        VersionChange::Upgrade => format!(
            "🟢 版本更新\n\
            当前版本: {}\n\
            最新版本: {}\n\n\
            更新内容:\n{}",
            current_version, target_version, notes
        ),

        VersionChange::Same => format!(
            "✅ 版本相同\n\
            当前版本: {}\n\
            最新版本: {}\n\n\
            无需更新",
            current_version, target_version
        ),
        VersionChange::Invalid => format!(
            "❌ 版本格式无效\n\
            当前版本: {}\n\
            目标版本: {}\n\n\
            无法比较版本",
            current_version, target_version
        ),
    }
}
