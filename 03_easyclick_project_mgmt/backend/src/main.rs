/*! 
  * EC Project Manager - 主程序入口
  * 
  * @author 老鬼 <1156346325@qq.com>
  * @官网: https://junjie.laoguicom.top
  * @开源地址: https://gitee.com/Mr_laogui/easy-click-project-management
  * @version 1.0.0
  * @license MIT
  * @copyright (c) 2025 EC Project Manager
  * @description 系统主入口，负责启动HTTP服务器
  *  - 初始化数据库连接池
  *  - 配置CORS跨域支持
  *  - 配置压缩中间件
  *  - 配置日志记录
  *  - 注册所有API路由
  *  - 启动TCP监听服务
  * 
  * 本项目遵循MIT开源协议，您可以自由使用、修改和分发本代码，但请保留上述版权信息。
  */

mod config;
mod db;
mod models;
mod services;
mod handlers;
mod api;
mod utils;

use salvo::prelude::*;
use salvo::cors::Cors;
use salvo::compression::Compression;
use salvo::logging::Logger;
use salvo::http::Method;
use salvo::Service;
use tracing_appender::rolling;
use tracing_subscriber::{fmt, layer::SubscriberExt, util::SubscriberInitExt};

#[tokio::main]
async fn main() {
    dotenv::dotenv().ok();

    let file_appender = rolling::daily("logs", "server.log");
    let (non_blocking, _guard) = tracing_appender::non_blocking(file_appender);

    tracing_subscriber::registry()
        .with(
            fmt::layer()
                .with_writer(std::io::stdout)
                .with_ansi(true)
        )
        .with(
            fmt::layer()
                .with_writer(non_blocking)
                .with_ansi(false)
        )
        .init();

    db::init_pool().await;

    let cors = Cors::new()
        .allow_origin("*")
        .allow_methods(vec![Method::GET, Method::POST, Method::PUT, Method::PATCH, Method::DELETE])
        .allow_headers(vec!["*"])
        .into_handler();

    let router = Router::new()
        .hoop(cors)
        .hoop(Compression::new())
        .push(
            Router::with_path("api")
                .push(api::projects::router())
                .push(api::hot_updates::router())
                .push(api::bugs::router())
                .push(api::resources::router())
                .push(api::history::router())
                .push(api::dashboard::router())
        );

    let service = Service::new(router).hoop(Logger::new());

    let addr = format!("{}:{}", config::CONFIG.server.host, config::CONFIG.server.port);

    tracing::info!("Server listening on {}", addr);

    let acceptor = TcpListener::new(addr).bind().await;
    Server::new(acceptor).serve(service).await;
}
