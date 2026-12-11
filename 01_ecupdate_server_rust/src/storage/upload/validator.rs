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

use super::UploadResult;
use crate::storage::comparator::{compare_versions, UpdateScenario, VersionChange};
use crate::storage::meta::{ProjectConfig, VersionMeta};
use std::path::Path;

/// 前端上传参数（与upload.html表单完全匹配）
#[derive(Debug, Clone)]
pub struct UploadParams {
    pub project_name: String,  // 项目名称
    pub version: String,       // 版本号
    pub md5: String,           // MD5值
    pub msg: Option<String>,   // 更新消息（可选）
    pub timeout: u32,          // 下载超时时间（秒）
    pub dialog: bool,          // 是否显示对话框
    pub force: bool,           // 是否强制更新
    pub confirm_replace: bool, // 是否确认替换
    pub project_type: Option<String>, // 项目类型（android/ios）
}

/// 上传验证结果
pub struct Validation {
    pub result: UploadResult,
}

/// 判断版本号是否为整数（iOS）
fn is_integer_version(version: &str) -> bool {
    version.chars().all(|c| c.is_ascii_digit())
}

/// 判断版本号是否为三段式（Android）
fn is_semver_version(version: &str) -> bool {
    version.contains('.') && version.split('.').count() == 3
}

/// 验证上传文件有效性
pub fn validate_upload(params: UploadParams, base_dir: &Path) -> Validation {
    // 1. 验证参数完整性
    if params.project_name.is_empty() || params.version.is_empty() || params.md5.is_empty() {
        return Validation {
            result: UploadResult::InvalidInput(String::from("缺少必要参数")),
        };
    }

    // 2. 验证项目名称格式
    if !VersionMeta::validate_version_format(&params.project_name) {
        return Validation {
            result: UploadResult::InvalidInput("项目名称只能包含字母数字和_-".to_string()),
        };
    }

    // 3. 验证版本号格式（自动识别整数或三段式）
    let version_valid = is_integer_version(&params.version) || is_semver_version(&params.version);

    if !version_valid {
        return Validation {
            result: UploadResult::InvalidInput("版本号格式无效，请使用整数(如1)或三段式(如1.0.0)".to_string()),
        };
    }

    // 2. 检查MD5格式
    if params.md5.len() != 32 {
        return Validation {
            result: UploadResult::InvalidHash,
        };
    }

    // 3. 检查项目是否存在
    let project_exists = ProjectConfig::exists(&params.project_name, base_dir).unwrap_or(false);

    if !project_exists {
        // 首次上传
        return Validation {
            result: UploadResult::FirstUpload,
        };
    }

    // 4. 检查版本冲突
    if let Ok(Some(_existing)) =
        VersionMeta::find_version(&params.project_name, &params.version, base_dir)
    {
        if !params.force && !params.confirm_replace {
            return Validation {
                result: UploadResult::VersionExists,
            };
        }
    }

    // 5. 比较版本
    if let Ok(Some(active)) = ProjectConfig::get_active_version(&params.project_name, base_dir) {
        let change = compare_versions(&active, &params.version, UpdateScenario::UploadUpdate);
        let _change_type = match change {
            VersionChange::Upgrade => "upgrade".to_string(),
            VersionChange::Downgrade => "downgrade".to_string(),
            VersionChange::Same => "same".to_string(),
            _ => "invalid".to_string(),
        };

        return Validation {
            result: if params.dialog {
                UploadResult::VersionChangeRequiresConfirmation
            } else {
                UploadResult::Ready
            },
        };
    }

    // 准备上传
    Validation {
        result: UploadResult::Ready,
    }
}

// 保留原有版本验证函数，但不再使用
#[allow(dead_code)]
fn is_valid_version(version: &str) -> bool {
    version
        .chars()
        .all(|c| c.is_ascii_alphanumeric() || c == '.')
}
