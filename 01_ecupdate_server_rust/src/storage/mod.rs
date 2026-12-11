/*!
 * EasyClick 项目热更新系统 - 存储模块
 *
 * @author 老鬼 <1156346325@qq.com>
 * @version 2.0.0 [RUST重构版]
 * @license MIT
 * @copyright (c) 2025 EasyClick Team
 * @description 负责文件存储和版本管理的核心功能
 *  - 文件上传/下载处理
 *  - 版本控制
 *  - 元数据管理
 *  - 文件比较和验证
 * @repository https://gitee.com/Mr_laogui/EasyClickupdateIecRust
 *
 * 本项目遵循MIT开源协议，您可以自由使用、修改和分发本代码，但请保留上述版权信息。
 */
//!
//! 模块组成:
//! - file: 基础文件操作
//! - meta: 元数据管理
//! - comparator: 版本比较工具

pub mod file;
pub mod meta;
pub mod comparator;
pub mod upload;
pub mod download;
pub mod update;
pub mod version;

pub use comparator::compare_versions;