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

use thiserror::Error;

pub mod project;
pub mod version;

#[derive(Error, Debug)]
pub enum MetaError {
    #[error("Project config error: {0}")]
    Project(#[from] project::ProjectConfigError),

    #[error("Version meta error: {0}")]
    Version(#[from] version::MetaError),
}

pub use project::ProjectConfig;
pub use version::{MetaStorage, VersionMeta};
