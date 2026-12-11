/*!
 * EasyClick 项目热更新系统 - 主程序入口
 *
 * @author 老鬼 <1156346325@qq.com>
 * @version 2.0.0 [RUST重构版]
 * @license MIT
 * @copyright (c) 2025 EasyClick Team
 * @description 负责初始化并启动HTTP服务
 *  - 配置加载和初始化
 *  - 路由设置
 *  - 服务启动和管理
 * @repository https://gitee.com/Mr_laogui/EasyClickupdateIecRust
 *
 * 本项目遵循MIT开源协议，您可以自由使用、修改和分发本代码，但请保留上述版权信息。
 */

use actix_files::Files;
use actix_web::{get, web, App, HttpResponse, HttpServer};
mod config;
mod middleware;
mod server;
mod storage;
mod utils;

use chrono;

#[get("/favicon.ico")]
async fn favicon() -> actix_web::Result<actix_files::NamedFile> {
    Ok(actix_files::NamedFile::open("./static/favicon.ico")?)
}

#[actix_web::main]
async fn main() -> std::io::Result<()> {
    // 初始化并记录启动日志
    let _ = server::LOGGER.info(&format!(
        "应用启动初始化 - 版本: {} - 时间: {}",
        env!("CARGO_PKG_VERSION"),
        chrono::Local::now().format("%Y-%m-%d %H:%M:%S")
    ));

    let _ = server::LOGGER.info("系统初始化完成，开始提供服务");
    env_logger::Builder::from_default_env()
        .filter_level(log::LevelFilter::Info)
        .init();

    // 加载配置文件
    let app_config = match config::AppConfig::load() {
        Ok(config) => config,
        Err(_e) => config::AppConfig::default(),
    };

    server::cleanup_temp_files();

    let app_state = web::Data::new(server::AppState::default());
    server::init_state_from_disk(app_state.get_ref());

    let bind_addr = format!("0.0.0.0:{}", app_config.server.port);

    HttpServer::new(move || {
        App::new()
            .wrap(middleware::RequestLogger)
            .app_data(app_state.clone())
            .app_data(web::PayloadConfig::new(
                app_config.server.max_file_size as usize,
            ))
            .service(web::resource("/api/get/projects").to(server::get_projects))
            .service(web::resource("/api/get/system-stats").to(server::get_system_stats))
            .service(web::resource("/api/check/update").to(server::check_update))
            .service(web::resource("/api/upload/file").to(server::upload_file))
            .service(web::resource("/api/download/file/{project}/{file}").to(server::download))
            .service(web::resource("/api/download/{project}/latest").to(server::download_latest))
            .service(web::resource("/api/get/log").route(web::get().to(server::get_log)))
            .service(web::resource("/api/clear/log").route(web::delete().to(server::clear_log)))
            .service(
                web::resource("/server.log")
                    .route(web::get().to(server::get_log))
                    .route(web::delete().to(server::clear_log)),
            )
            .service(web::resource("/api/project").route(web::delete().to(server::delete_project)))
            .service(web::resource("/api/version").route(web::delete().to(server::delete_version)))
            .service(
                web::resource("/api/versions/cleanup")
                    .route(web::delete().to(server::cleanup_versions)),
            )
            .service(
                web::resource("/api/project/status")
                    .route(web::put().to(server::set_project_status)),
            )
            .service(web::resource("/api/versions").route(web::get().to(server::get_versions)))
            .service(
                web::resource("/api/version/switch").route(web::post().to(server::switch_version)),
            )
            .service(
                web::resource("/api/version/rollback")
                    .route(web::post().to(server::rollback_version)),
            )
            .app_data(app_state.clone())
            .service(Files::new("/static", "./static"))
            .service(web::resource("/").to(|| async {
                HttpResponse::Found()
                    .append_header(("Location", "/static/upload.html"))
                    .finish()
            }))
            .service(web::resource("/version-manager").to(|| async {
                HttpResponse::Found()
                    .append_header(("Location", "/static/version-manager.html"))
                    .finish()
            }))
            .service(web::resource("/upload").to(|| async {
                HttpResponse::Found()
                    .append_header(("Location", "/static/upload.html"))
                    .finish()
            }))
            .service(web::resource("/logs.html").to(|| async {
                HttpResponse::Found()
                    .append_header(("Location", "/static/logs.html"))
                    .finish()
            }))

        // API路由保持不变
    })
    .workers(app_config.server.workers as usize) // 配置工作线程数量
    .bind(&bind_addr)?
    .keep_alive(std::time::Duration::from_secs(75)) // 增加keepalive超时
    .client_request_timeout(std::time::Duration::from_secs(60)) // 客户端超时60秒
    .run()
    .await
}
