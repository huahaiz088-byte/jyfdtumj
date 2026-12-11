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

use std::path::PathBuf;
use thiserror::Error;

#[derive(Error, Debug)]
pub enum VersionError {
    #[error("Meta error: {0}")]
    Meta(#[from] crate::storage::meta::MetaError),

    #[error("Download error: {0}")]
    Download(#[from] crate::storage::download::DownloadError),

    #[error("Version not found: {0}")]
    NotFound(String),

    #[error("Project disabled")]
    ProjectDisabled,

    #[error("Version conflict: {0}")]
    Conflict(String),

    #[error("Rollback failed: {0}")]
    RollbackFailed(String),

    #[error("Activation failed for {version} at {path}")]
    #[allow(dead_code)]
    ActivationFailed { version: String, path: PathBuf },

    #[error("IO error: {0}")]
    Io(String),
}

impl From<crate::storage::meta::version::MetaError> for VersionError {
    fn from(error: crate::storage::meta::version::MetaError) -> Self {
        VersionError::Meta(crate::storage::meta::MetaError::Version(error))
    }
}

impl From<crate::storage::meta::project::ProjectConfigError> for VersionError {
    fn from(error: crate::storage::meta::project::ProjectConfigError) -> Self {
        VersionError::Meta(crate::storage::meta::MetaError::Project(error))
    }
}
