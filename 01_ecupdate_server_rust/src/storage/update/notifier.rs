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

use serde::Serialize;

/// 更新通知数据结构
#[derive(Debug, Serialize)]
pub struct UpdateNotification {
    pub download_url: String,
    pub version: String,
    pub dialog: bool,
    pub msg: String,
    pub force: bool,
    pub md5: String,
    /// Android使用此字段（超时时间，单位：秒）
    #[serde(skip_serializing_if = "Option::is_none")]
    pub timeout: Option<u64>,
    /// iOS使用此字段（下载超时时间，单位：秒）
    #[serde(skip_serializing_if = "Option::is_none")]
    pub download_timeout: Option<u64>,
}
