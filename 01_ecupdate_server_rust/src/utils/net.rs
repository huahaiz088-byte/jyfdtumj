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

/// 网络工具模块
pub struct NetUtils;

impl NetUtils {
    pub fn get_client_ip(req: &actix_web::dev::ServiceRequest) -> String {
        if let Some(forwarded_for) = req.headers().get("x-forwarded-for") {
            if let Ok(ips_str) = forwarded_for.to_str() {
                let ips: Vec<&str> = ips_str.split(',').map(|ip| ip.trim()).collect();
                for ip in &ips {
                    if !Self::is_private_ip(ip) {
                        return ip.to_string();
                    }
                }
                if let Some(first_ip) = ips.first() {
                    return first_ip.to_string();
                }
            }
        }
        if let Some(peer_addr) = req.peer_addr() {
            let ip = peer_addr.ip().to_string();
            if ip.starts_with("::ffff:") {
                return ip.replace("::ffff:", "");
            }
            return ip;
        }

        "127.0.0.1".to_string()
    }

    /// 检查是否为私有IP地址
    pub fn is_private_ip(ip: &str) -> bool {
        if ip.starts_with("10.")
            || ip.starts_with("172.") && Self::is_in_range_172(ip)
            || ip.starts_with("192.168.")
            || ip == "127.0.0.1"
        {
            true
        } else {
            false
        }
    }

    /// 检查172.16.0.0/12范围内的IP
    fn is_in_range_172(ip: &str) -> bool {
        if let Some(second_octet) = ip.split('.').nth(1) {
            if let Ok(num) = second_octet.parse::<u8>() {
                return num >= 16 && num <= 31;
            }
        }
        false
    }
}
