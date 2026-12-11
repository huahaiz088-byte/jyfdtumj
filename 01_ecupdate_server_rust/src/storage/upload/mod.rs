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

//! 文件上传服务模块

pub mod notifier;
pub mod processor;
pub mod validator;

use thiserror::Error;

/// 上传错误类型
#[derive(Error, Debug)]
pub enum UploadError {
    #[error("File too large")]
    #[allow(dead_code)]
    FileTooLarge,
    #[error("Storage full")]
    StorageFull,
    #[error("IO error: {0}")]
    Io(#[from] std::io::Error),
    #[error("Invalid file")]
    #[allow(dead_code)]
    InvalidFile,
    #[error("Invalid version")]
    #[allow(dead_code)]
    InvalidVersion,
    #[error("Invalid hash")]
    InvalidHash,
    #[error("Version change requires confirmation")]
    VersionChangeRequiresConfirmation,
    #[error("File rename failed: {0}")]
    FileRenameFailed(String),
    #[error("版本数量过多({0}个，超过上限{1})，请先清理旧版本")]
    TooManyVersions(usize, usize),
    #[error("项目 '{0}' 已存在")]
    ProjectExists(String),
    #[error("项目类型不匹配: 现有项目类型为 {existing}, 但上传类型为 {upload}")]
    ProjectTypeMismatch { existing: String, upload: String },
}

/// 上传结果类型
#[derive(Debug)]
pub enum UploadResult {
    VersionExists,
    InvalidFile,
    InvalidVersion,
    InvalidHash,
    StorageError,
    FileTooLarge,
    StorageFull,
    FirstUpload,
    VersionChangeRequiresConfirmation, // 版本变更需要确认(409)
    TooManyVersions((), ()),     // 版本数量超限(409)
    Ready,
    InvalidInput(String), // 参数验证错误
}

impl From<crate::storage::meta::project::ProjectConfigError> for UploadResult {
    fn from(error: crate::storage::meta::project::ProjectConfigError) -> Self {
        match error {
            crate::storage::meta::project::ProjectConfigError::Io(_) => UploadResult::StorageError,
            crate::storage::meta::project::ProjectConfigError::Deserialize(_) => {
                UploadResult::InvalidFile
            }
        }
    }
}

impl From<UploadError> for UploadResult {
    fn from(error: UploadError) -> Self {
        match error {
            UploadError::FileTooLarge => UploadResult::FileTooLarge,
            UploadError::StorageFull => UploadResult::StorageFull,
            UploadError::InvalidFile => UploadResult::InvalidFile,
            UploadError::InvalidVersion => UploadResult::InvalidVersion,
            UploadError::InvalidHash => UploadResult::InvalidHash,
            UploadError::VersionChangeRequiresConfirmation => {
                UploadResult::VersionChangeRequiresConfirmation
            }
            UploadError::FileRenameFailed(_) => UploadResult::StorageError,
            UploadError::TooManyVersions(_, _) => {
                UploadResult::TooManyVersions((), ())
            }
            UploadError::ProjectExists(msg) => UploadResult::InvalidInput(msg),
            UploadError::ProjectTypeMismatch { .. } => UploadResult::InvalidInput(error.to_string()),
            _ => UploadResult::StorageError,
        }
    }
}
