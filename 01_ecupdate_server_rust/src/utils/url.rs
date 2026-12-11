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

use actix_web::HttpRequest;

/// 从请求上下文中获取基础URL
pub fn get_base_url(request: &HttpRequest) -> String {
    let conn_info = request.connection_info();
    let host = conn_info.host();
    let scheme = conn_info.scheme();

    // 强制包含端口号
    if let Some(port_str) = request
        .headers()
        .get("x-forwarded-port")
        .and_then(|p| p.to_str().ok())
    {
        // 使用X-Forwarded-Port头中的端口号
        format!(
            "{}://{}:{}",
            scheme,
            host.split(':').next().unwrap_or(host),
            port_str
        )
    } else {
        // 如果没有X-Forwarded-Port头，使用连接信息中的端口
        // 注意：这里假设host已经包含端口号（如反向代理配置正确）
        format!("{}://{}", scheme, host)
    }
}

/// 生成启用版本的下载URL
pub fn generate_active_version_url(base_url: &str, project: &str) -> String {
    format!("{}/api/download/{}/latest", base_url, project)
}

/// 生成指定版本的下载URL (匹配路由格式)
pub fn generate_version_url(base_url: &str, project: &str, file_name: &str) -> String {
    format!("{}/api/download/file/{}/{}", base_url, project, file_name)
}
