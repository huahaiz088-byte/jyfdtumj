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


//! 版本更新检查模块

pub mod checker;
pub mod notifier;
pub mod validator;

pub use notifier::UpdateNotification;
 

/// 更新检查结果
#[derive(Debug)]
pub enum UpdateResult {
    NeedUpdate(UpdateNotification),
    SameVersion,
    ProjectDisabled,
    InvalidInput(String),
    #[allow(dead_code)]
    VersionInactive(String) // 版本未激活状态
}