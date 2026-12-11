/*!
 * EasyClick 项目热更新系统 - 中间件模块
 *
 * @author 老鬼 <1156346325@qq.com>
 * @version 2.0.0 [RUST重构版]
 * @license MIT
 * @copyright (c) 2025 EasyClick Team
 * @description 负责处理HTTP请求和响应的中间件
 *  - 请求日志记录
 *  - 错误处理
 *  - 请求验证
 * @repository https://gitee.com/Mr_laogui/EasyClickupdateIecRust
 *
 * 本项目遵循MIT开源协议，您可以自由使用、修改和分发本代码，但请保留上述版权信息。
 */

use crate::utils::logger::{LogLevel, LogMeta, SimpleLogger};
use crate::utils::net::NetUtils;
use actix_web::{
    dev::{Service, ServiceRequest, ServiceResponse, Transform},
    Error,
};
use futures_util::future::{ok, FutureExt, Ready};
use once_cell::sync::Lazy;
use std::future::Future;
use std::pin::Pin;
use std::task::{Context, Poll};
use std::time::Instant;

static REQUEST_LOGGER: Lazy<SimpleLogger> = Lazy::new(|| {
    SimpleLogger::new("api/logs", LogLevel::Info).expect("Failed to initialize request logger")
});

// 自定义REQUEST级别日志中间件
pub struct RequestLogger;

impl<S, B> Transform<S, ServiceRequest> for RequestLogger
where
    S: Service<ServiceRequest, Response = ServiceResponse<B>, Error = Error>,
    S::Future: 'static,
    B: 'static,
{
    type Response = ServiceResponse<B>;
    type Error = Error;
    type InitError = ();
    type Transform = RequestLoggerMiddleware<S>;
    type Future = Ready<Result<Self::Transform, Self::InitError>>;

    fn new_transform(&self, service: S) -> Self::Future {
        ok(RequestLoggerMiddleware { service })
    }
}

pub struct RequestLoggerMiddleware<S> {
    service: S,
}

impl<S, B> Service<ServiceRequest> for RequestLoggerMiddleware<S>
where
    S: Service<ServiceRequest, Response = ServiceResponse<B>, Error = Error>,
    S::Future: 'static,
    B: 'static,
{
    type Response = ServiceResponse<B>;
    type Error = Error;
    type Future = Pin<Box<dyn Future<Output = Result<Self::Response, Self::Error>>>>;

    fn poll_ready(&self, cx: &mut Context<'_>) -> Poll<Result<(), Self::Error>> {
        self.service.poll_ready(cx)
    }

    fn call(&self, req: ServiceRequest) -> Self::Future {
        let start_time = Instant::now();
        let path = req.path().to_string();
        let method = req.method().to_string();
        let client_ip = get_client_ip(&req);
        let user_agent = req
            .headers()
            .get("user-agent")
            .and_then(|h| h.to_str().ok())
            .map(|s| s.to_string());

        let should_log = !(path.starts_with("/static/")
            || path.starts_with("/api/get/log")
            || path.starts_with("/api/get/system-stats")
            || path.starts_with("/api/get/projects")
            || (path.starts_with("/api/versions") && method == "GET"));

        let fut = self.service.call(req);

        async move {
            let res = fut.await?;
            if !should_log {
                return Ok(res);
            }

            let _method = method;
            let path = path;

            let status = res.status().as_u16();
            let duration = start_time.elapsed().as_millis();

            let meta = LogMeta {
                client_ip: Some(client_ip),
                project: None,
                request_id: None,
                method: Some(_method),
                path: Some(path),
                status_code: Some(status),
                duration_ms: Some(duration),
                user_agent,
            };

            REQUEST_LOGGER
                .request(&format!("{} - {}ms", status, duration), meta)
                .unwrap_or_else(|e| eprintln!("Failed to log request: {}", e));

            Ok(res)
        }
        .boxed_local()
    }
}

// 获取客户端IP地址
fn get_client_ip(req: &ServiceRequest) -> String {
    NetUtils::get_client_ip(req)
}
