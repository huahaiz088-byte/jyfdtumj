/*!
 * EasyClick 项目热更新系统 - 核心服务模块
 *
 * @author 老鬼 <1156346325@qq.com>
 * @version 2.0.0 [RUST重构版]
 * @license MIT
 * @copyright (c) 2025 EasyClick Team
 * @description 负责实现核心业务逻辑
 *  - 文件上传/下载处理
 *  - 版本管理
 *  - 项目状态管理
 *  - 日志处理
 * @repository https://gitee.com/Mr_laogui/EasyClickupdateIecRust
 *
 * 本项目遵循MIT开源协议，您可以自由使用、修改和分发本代码，但请保留上述版权信息。
 */

use crate::{
    config,
    storage::{
        comparator::{compare_versions, UpdateScenario, VersionChange},
        download::{processor, validator, DownloadError},
        meta::project::ProjectConfig,
        update::{checker::check_update as check_update_fn, UpdateResult},
        upload::{
            notifier::UploadProgress,
            processor::process_upload,
            validator::{validate_upload, UploadParams},
            UploadError, UploadResult,
        },
        version::{error::VersionError, manager::VersionManager},
    },
    utils,
    utils::logger::LogError,
    utils::system_monitor::get_system_metrics,
};

impl Default for ProjectConfig {
    fn default() -> Self {
        Self {
            name: String::new(),
            enabled: true,
            first_upload_time: String::new(),
            current_version: String::new(),
            versions: Vec::new(),
            settings: Default::default(),
        }
    }
}
use actix_multipart::Multipart;
use actix_web::{web, HttpResponse};
use serde::Deserialize;
use futures_util::StreamExt;
use serde::Serialize;
use serde_json::{json, Value};
use std::{
    collections::HashMap,
    fs,
    path::PathBuf,
    sync::{Arc, Mutex},
};

#[derive(Serialize, Deserialize)]
pub struct UpdateRequest {
    project: String,
    version: String,
}

#[derive(Serialize, Deserialize)]
struct SystemStats {
    cpu: CpuStats,
    memory: MemoryStats,
    disk: DiskStats,
    #[serde(rename = "appMemory")]
    app_memory: u64,
}

#[derive(Serialize, Deserialize)]
struct CpuStats {
    usage: f64,
    cores: u32,
}

#[derive(Serialize, Deserialize)]
struct MemoryStats {
    total: u64,
    used: u64,
    free: u64,
    usage: f64,
}

#[derive(Serialize, Deserialize)]
struct DiskStats {
    usage: f64,
    #[serde(rename = "freeGB")]
    free_gb: String,
    #[serde(rename = "totalGB")]
    total_gb: String,
    #[serde(rename = "usedGB")]
    used_gb: String,
    #[serde(rename = "usageDisplay")]
    usage_display: String,
}

pub struct AppState {
    pub files: Mutex<HashMap<String, String>>,
    pub projects_dir: PathBuf,
    pub concurrent_downloads: Mutex<u32>, // 并发下载计数器
}

const MAX_CONCURRENT_DOWNLOADS: u32 = 100; // 最大并发下载数

impl Default for AppState {
    fn default() -> Self {
        let config = config::AppConfig::load().unwrap_or_default();

        // 打印配置信息用于调试
        let _ = LOGGER.info(&format!(
            "配置加载完成 - base_dir: {}, projects_dir: {}, logs_dir: {}",
            config.paths.base_dir, config.paths.projects_dir, config.paths.logs_dir
        ));

        // 构建绝对路径（基于当前工作目录）
        let current_dir = std::env::current_dir().unwrap_or_else(|_| PathBuf::from("."));
        let base_dir = current_dir.join(&config.paths.base_dir);

        // 打印完整路径用于调试
        let _ = LOGGER.info(&format!(
            "完整路径 - base_dir: {}, projects_dir: {}, logs_dir: {}",
            base_dir.display(),
            if config.paths.projects_dir.is_empty() {
                base_dir.join("projects").display().to_string()
            } else {
                base_dir
                    .join(&config.paths.projects_dir)
                    .display()
                    .to_string()
            },
            base_dir.join(&config.paths.logs_dir).display().to_string()
        ));

        // 如果projects_dir为空，使用默认值"projects"
        let projects_dir = if config.paths.projects_dir.is_empty() {
            base_dir.join("projects")
        } else {
            base_dir.join(&config.paths.projects_dir)
        };

        let logs_dir = base_dir.join(&config.paths.logs_dir);

        // 路径解析完成

        // 确保目录存在，递归创建所有父目录
        fs::create_dir_all(&projects_dir).unwrap_or_else(|e| {
            let _ = LOGGER.error(&format!(
                "无法创建项目目录 {}: {} (父目录: {})",
                projects_dir.display(),
                e,
                projects_dir
                    .parent()
                    .map(|p| p.display().to_string())
                    .unwrap_or_default()
            ));
            panic!("无法创建项目目录 {}: {}", projects_dir.display(), e);
        });
        fs::create_dir_all(&logs_dir).unwrap_or_else(|e| {
            let _ = LOGGER.error(&format!(
                "无法创建日志目录 {}: {} (父目录: {})",
                logs_dir.display(),
                e,
                logs_dir
                    .parent()
                    .map(|p| p.display().to_string())
                    .unwrap_or_default()
            ));
            panic!("无法创建日志目录 {}: {}", logs_dir.display(), e);
        });

        // 路径验证完成

        AppState {
            files: Mutex::new(HashMap::new()),
            projects_dir,
            concurrent_downloads: Mutex::new(0),
        }
    }
}

fn log_info(line: &str) {
    // 日志输出
    // 同时写入日志文件
    let _ = LOGGER.info(line);
}

fn log_startup_info() {
    let _ = LOGGER.info(&format!(
        "应用启动初始化 - 版本: {} - 时间: {}",
        env!("CARGO_PKG_VERSION"),
        chrono::Local::now().format("%Y-%m-%d %H:%M:%S")
    ));

    let _ = LOGGER.info("系统初始化完成，开始提供服务");
}

pub async fn get_projects(
    _query: web::Query<HashMap<String, String>>,
    data: web::Data<AppState>,
) -> HttpResponse {
    let mut projects = Vec::new();

    if let Ok(entries) = fs::read_dir(&data.projects_dir) {
        for entry in entries.flatten() {
            if let Ok(file_type) = entry.file_type() {
                if file_type.is_dir() {
                    let project_name = entry.file_name().to_string_lossy().to_string();
                    projects.push(project_name);
                }
            }
        }
    }

    HttpResponse::Ok().json(projects)
}

use std::time::{SystemTime, UNIX_EPOCH};

static CACHED_STATS: once_cell::sync::Lazy<Arc<Mutex<Option<(u64, String)>>>> =
    once_cell::sync::Lazy::new(|| Arc::new(Mutex::new(None)));

pub async fn get_system_stats(
    _query: web::Query<HashMap<String, String>>,
    data: web::Data<AppState>,
) -> HttpResponse {
    // 检查缓存，10分钟内不重复计算
    let now = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_secs();

    let mut cache = CACHED_STATS.lock().unwrap();
    if let Some((time, response_str)) = cache.as_ref() {
        if now - time < 600 {
            // 10分钟缓存
            return HttpResponse::Ok()
                .content_type("application/json")
                .body(response_str.clone());
        }
    }

    // 使用系统监控模块获取数据
    match get_system_metrics(&data.projects_dir.to_string_lossy()) {
        Ok(metrics) => {
            let stats = SystemStats {
                cpu: CpuStats {
                    usage: metrics.cpu_usage as f64 / 100.0,
                    cores: metrics.cpu_cores as u32,
                },
                memory: MemoryStats {
                    total: (metrics.memory_total_gb * 1024.0 * 1024.0 * 1024.0) as u64,
                    used: (metrics.memory_used_gb * 1024.0 * 1024.0 * 1024.0) as u64,
                    free: ((metrics.memory_total_gb - metrics.memory_used_gb)
                        * 1024.0
                        * 1024.0
                        * 1024.0) as u64,
                    usage: metrics.memory_usage as f64 / 100.0,
                },
                disk: DiskStats {
                    usage: metrics.disk_usage as f64 / 100.0,
                    free_gb: format!("{:.2}GB", metrics.disk_total_gb - metrics.disk_used_gb),
                    total_gb: format!("{:.2}GB", metrics.disk_total_gb),
                    used_gb: format!("{:.2}GB", metrics.disk_used_gb),
                    usage_display: format!(
                        "{:.1}% ({:.2}GB可用)",
                        metrics.disk_usage,
                        metrics.disk_total_gb - metrics.disk_used_gb
                    ),
                },
                app_memory: (metrics.process_memory_mb * 1024.0 * 1024.0) as u64,
            };

            let response_str = serde_json::to_string(&stats).unwrap_or_default();
            *cache = Some((now, response_str));
            HttpResponse::Ok().json(stats)
        }
        Err(e) => HttpResponse::InternalServerError().json(json!({
            "error": format!("获取系统信息失败: {}", e)
        })),
    }
}

pub async fn check_update(
    query: web::Query<UpdateRequest>,
    data: web::Data<AppState>,
    req: actix_web::HttpRequest,
) -> HttpResponse {
    let client_ip = get_client_ip(&req).clone();
    let start_time = std::time::Instant::now();

    log_write_with_context(
        &format!(
            "UPDATE_REQUEST_START project={} version={}",
            query.project, query.version
        ),
        "REQUEST",
        None,
        Some(client_ip.clone()),
    )
    .await;

    match check_update_fn(&req, &query.project, &query.version, &data.projects_dir) {
        UpdateResult::NeedUpdate(notification) => {
            let mut context = HashMap::new();
            context.insert("project".to_string(), Value::String(query.project.clone()));
            context.insert("version".to_string(), Value::String(query.version.clone()));
            context.insert(
                "latest_version".to_string(),
                Value::String(notification.version.clone()),
            );

            let mut log_context = context.clone();
            log_context.insert(
                "current_version".to_string(),
                Value::String(query.version.clone()),
            );
            log_context.insert(
                "target_version".to_string(),
                Value::String(notification.version.clone()),
            );
            log_write_with_context(
                &format!(
                    "版本检查: 需要更新 (当前: {} → 最新: {})",
                    query.version, notification.version
                ),
                "REQUEST",
                Some(log_context),
                Some(client_ip.clone()),
            )
            .await;

            let duration_ms = start_time.elapsed().as_millis();
            let mut context = HashMap::new();
            context.insert("project".to_string(), Value::String(query.project.clone()));
            context.insert("version".to_string(), Value::String(query.version.clone()));
            context.insert(
                "latest_version".to_string(),
                Value::String(notification.version.clone()),
            );
            context.insert("duration_ms".to_string(), Value::from(duration_ms as u64));
            context.insert("status_code".to_string(), Value::from(200));

            log_write_with_context(
                &format!("UPDATE_REQUEST_COMPLETE status=200 duration_ms={} project={} version={} latest={}", 
                    duration_ms, query.project, query.version, notification.version),
                "REQUEST",
                Some(context),
                Some(client_ip),
            ).await;
            let base_url = utils::url::get_base_url(&req);
            let download_url = utils::url::generate_active_version_url(&base_url, &query.project);
            
            // 构建响应，根据项目类型添加对应的timeout字段
            let mut response = json!({
                "needUpdate": true,
                "version": notification.version,
                "download_url": download_url,
                "md5": notification.md5,
                "force": notification.force,
                "msg": notification.msg,
                "dialog": notification.dialog
            });
            
            // 根据项目类型添加对应的timeout字段
            if let Some(t) = notification.timeout {
                response["timeout"] = json!(t);
            }
            if let Some(dt) = notification.download_timeout {
                response["download_timeout"] = json!(dt);
            }
            
            HttpResponse::Ok().json(response)
        }
        UpdateResult::SameVersion => HttpResponse::Ok().json(json!({
            "needUpdate": false,
            "version": query.version,
            "msg": "当前已是最新版本"
        })),
        UpdateResult::ProjectDisabled => {
            let mut context = HashMap::new();
            context.insert("project".to_string(), Value::String(query.project.clone()));
            context.insert("status".to_string(), Value::String("disabled".to_string()));

            log_write_with_context(
                "版本检查: 项目已禁用",
                "WARN",
                Some(context),
                Some(client_ip),
            )
            .await;
            HttpResponse::Ok().json(json!({
                "status": "disabled",
                "message": "项目已禁用"
            }))
        }
        UpdateResult::InvalidInput(msg) => {
            let mut context = HashMap::new();
            context.insert("project".to_string(), Value::String(query.project.clone()));
            context.insert("version".to_string(), Value::String(query.version.clone()));
            context.insert(
                "reason".to_string(),
                Value::String("INVALID_VERSION_FORMAT".to_string()),
            );

            log_write_with_context(
                "版本检查失败: 无效的版本格式",
                "ERROR",
                Some(context),
                Some(client_ip),
            )
            .await;
            HttpResponse::BadRequest().json(json!({
                "error": msg,
                "version": query.version,
                "solution": "请检查版本号格式是否正确"
            }))
        }
        UpdateResult::VersionInactive(msg) => {
            log_write_with_context(
                &format!(
                    "UPDATE_CHECK project={} version={} status=inactive",
                    query.project, query.version
                ),
                "ERROR",
                None,
                Some(client_ip),
            )
            .await;
            HttpResponse::Ok().json(json!({
                "status": "inactive",
                "message": format!("当前版本未激活: {}", msg),
                "solution": "请联系管理员激活该版本"
            }))
        }
    }
}

pub async fn upload_file(
    mut payload: Multipart,
    data: web::Data<AppState>,
    req: actix_web::HttpRequest,
) -> HttpResponse {
    let client_ip = get_client_ip(&req);
    let start_time = std::time::Instant::now();

    log_write_with_context(
        &format!("REQUEST_START method=POST path={}", req.path()),
        "REQUEST",
        None,
        Some(client_ip.clone()),
    )
    .await;

    let mut file_content = Vec::new();
    let mut params = UploadParams {
        project_name: String::new(),
        version: String::new(),
        md5: String::new(),
        msg: None,
        timeout: 300, // 默认超时时间
        dialog: false,
        force: false,
        confirm_replace: false,
        project_type: None, // 项目类型（android/ios）
    };

    let mut received_fields = HashMap::new();

    while let Some(item) = payload.next().await {
        let mut field = match item {
            Ok(f) => f,
            Err(e) => {
                log_write_with_context(
                    &format!("UPLOAD_FIELD_INIT_ERROR error={:?} ip={}", e, client_ip),
                    "ERROR",
                    None,
                    Some(client_ip.clone()),
                )
                .await;
                return HttpResponse::BadRequest().json(json!({"error": "表单字段初始化失败"}));
            }
        };
        let field_name = field.name().to_string();

        match field_name.as_str() {
            "iecFile" => {
                // 处理文件内容
                let mut file_size = 0;
                while let Some(chunk) = field.next().await {
                    match chunk {
                        Ok(data) => {
                            file_size += data.len();
                            file_content.extend_from_slice(&data);
                        }
                        Err(e) => {
                            log_write_with_context(
                                &format!("UPLOAD_CHUNK_ERROR error={:?} size={}", e, file_size),
                                "ERROR",
                                None,
                                Some(client_ip.clone()),
                            )
                            .await;
                            return HttpResponse::BadRequest().json(json!({
                                "error": "文件块处理失败",
                                "uploaded_size": file_size
                            }));
                        }
                    }
                }
                received_fields.insert("iecFile_size", file_size.to_string());

                let _metrics = match utils::system_monitor::get_system_metrics(
                    &data.projects_dir.to_string_lossy(),
                ) {
                    Ok(m) => m,
                    Err(e) => {
                        log_write_with_context(
                            &format!("DISK_SPACE_CHECK_ERROR error={:?}", e),
                            "ERROR",
                            None,
                            Some(client_ip.clone()),
                        )
                        .await;
                        return HttpResponse::InternalServerError().json(json!({
                            "error": "无法检查磁盘空间",
                            "details": e.to_string()
                        }));
                    }
                };
            }
            "projectName" => {
                let _content = String::new();
                while let Some(chunk) = field.next().await {
                    let data = match chunk {
                        Ok(d) => d,
                        Err(e) => {
                            log_write_with_context(
                                &format!(
                                    "UPLOAD_FIELD_ERROR field={} error={:?} ip={}",
                                    field_name, e, client_ip
                                ),
                                "ERROR",
                                None,
                                Some(client_ip.clone()),
                            )
                            .await;
                            return HttpResponse::BadRequest()
                                .json(json!({"error": "项目名字段处理失败"}));
                        }
                    };
                    params.project_name = String::from_utf8_lossy(&data).trim().to_string();
                }
            }
            "version" => {
                while let Some(chunk) = field.next().await {
                    let data = match chunk {
                        Ok(d) => d,
                        Err(e) => {
                            log_write_with_context(
                                &format!("UPLOAD_FIELD_ERROR error={:?}", e),
                                "ERROR",
                                None,
                                Some(client_ip.clone()),
                            )
                            .await;
                            return HttpResponse::BadRequest()
                                .json(json!({"error": "版本字段处理失败"}));
                        }
                    };
                    params.version = String::from_utf8_lossy(&data).trim().to_string();
                }
            }
            "md5" => {
                while let Some(chunk) = field.next().await {
                    let data = match chunk {
                        Ok(d) => d,
                        Err(e) => {
                            log_write_with_context(
                                &format!("UPLOAD_FIELD_ERROR error={:?}", e),
                                "ERROR",
                                None,
                                Some(client_ip.clone()),
                            )
                            .await;
                            return HttpResponse::BadRequest()
                                .json(json!({"error": "MD5字段处理失败"}));
                        }
                    };
                    params.md5 = String::from_utf8_lossy(&data).trim().to_string();
                }
            }
            "msg" => {
                let mut content = String::new();
                while let Some(chunk) = field.next().await {
                    let data = match chunk {
                        Ok(d) => d,
                        Err(e) => {
                            log_write_with_context(
                                &format!("UPLOAD_FIELD_ERROR error={:?}", e),
                                "ERROR",
                                None,
                                Some(client_ip.clone()),
                            )
                            .await;
                            return HttpResponse::BadRequest()
                                .json(json!({"error": "消息字段处理失败"}));
                        }
                    };
                    content.push_str(&String::from_utf8_lossy(&data));
                }
                if !content.trim().is_empty() {
                    params.msg = Some(content.trim().to_string());
                }
            }
            "timeout" => {
                while let Some(chunk) = field.next().await {
                    match chunk {
                        Ok(data) => {
                            if let Ok(timeout) =
                                String::from_utf8_lossy(&data).trim().parse::<u32>()
                            {
                                params.timeout = timeout;
                            }
                        }
                        Err(e) => {
                            log_write_with_context(
                                &format!("UPLOAD_TIMEOUT_ERROR error={:?}", e),
                                "ERROR",
                                None,
                                Some(client_ip.clone()),
                            )
                            .await;
                            return HttpResponse::BadRequest()
                                .json(json!({"error": "超时时间处理失败"}));
                        }
                    }
                }
            }
            "dialog" => {
                params.dialog = true;
            }
            "force" => {
                let mut content = String::new();
                while let Some(chunk) = field.next().await {
                    let data = match chunk {
                        Ok(d) => d,
                        Err(e) => {
                            log_write_with_context(
                                &format!("UPLOAD_FORCE_ERROR error={:?}", e),
                                "ERROR",
                                None,
                                Some(client_ip.clone()),
                            )
                            .await;
                            return HttpResponse::BadRequest()
                                .json(json!({"error": "force字段处理失败"}));
                        }
                    };
                    content.push_str(&String::from_utf8_lossy(&data));
                }
                let content = content.trim().to_lowercase();
                params.force = matches!(content.as_str(), "true" | "1" | "yes" | "on");
                received_fields.insert("force", content);
            }
            "confirmReplace" => {
                let mut content = String::new();
                while let Some(chunk) = field.next().await {
                    let data = match chunk {
                        Ok(d) => d,
                        Err(e) => {
                            log_write_with_context(
                                &format!("UPLOAD_CONFIRM_ERROR error={:?}", e),
                                "ERROR",
                                None,
                                Some(client_ip.clone()),
                            )
                            .await;
                            return HttpResponse::BadRequest()
                                .json(json!({"error": "确认字段处理失败"}));
                        }
                    };
                    content.push_str(&String::from_utf8_lossy(&data));
                }
                received_fields.insert("confirmReplace", content.clone());
                params.confirm_replace = content.trim().eq_ignore_ascii_case("true");
            }
            "projectType" => {
                let mut content = String::new();
                while let Some(chunk) = field.next().await {
                    let data = match chunk {
                        Ok(d) => d,
                        Err(e) => {
                            log_write_with_context(
                                &format!("UPLOAD_PROJECT_TYPE_ERROR error={:?}", e),
                                "ERROR",
                                None,
                                Some(client_ip.clone()),
                            )
                            .await;
                            return HttpResponse::BadRequest()
                                .json(json!({"error": "项目类型字段处理失败"}));
                        }
                    };
                    content.push_str(&String::from_utf8_lossy(&data));
                }
                let project_type = content.trim().to_lowercase();
                if project_type == "android" || project_type == "ios" {
                    params.project_type = Some(project_type);
                }
            }
            _ => {}
        }
    }

    if params.project_name.is_empty() || params.version.is_empty() || params.md5.is_empty() {
        log_write_with_context(
            &format!(
                "UPLOAD_MISSING_PARAMS project={} version={} md5={} received_fields={:?}",
                params.project_name, params.version, params.md5, received_fields
            ),
            "ERROR",
            None,
            Some(client_ip.clone()),
        )
        .await;
        return HttpResponse::BadRequest().json(json!({
            "error": "缺少必要参数",
            "required_fields": ["projectName", "version", "md5"],
            "received_fields": received_fields.keys().collect::<Vec<_>>(),
            "details": {
                "projectName": params.project_name,
                "version": params.version,
                "md5": params.md5
            }
        }));
    }

    log_write_with_context(
        &format!(
            "UPLOAD_RECEIVED_PARAMS params={:?} received_fields={:?}",
            params, received_fields
        ),
        "DEBUG",
        None,
        Some(client_ip.clone()),
    )
    .await;

    if params.msg.is_none() {
        let now = chrono::Local::now().format("%Y-%m-%d %H:%M:%S").to_string();
        params.msg = Some(format!("修复部分问题 [{}]", now));
    }

    if file_content.is_empty() {
        log_write_with_context("UPLOAD_EMPTY_FILE", "ERROR", None, Some(client_ip.clone())).await;
        return HttpResponse::BadRequest().json(json!({"error": "文件内容为空"}));
    }

    let _progress = UploadProgress::new();

    let validation = validate_upload(params.clone(), &data.projects_dir);
    if let UploadResult::InvalidInput(msg) = validation.result {
        log_write_with_context(
            &format!("UPLOAD_VALIDATION_ERROR error={}", msg),
            "ERROR",
            None,
            Some(client_ip.clone()),
        )
        .await;
        return HttpResponse::BadRequest().json(json!({"error": msg}));
    }

    match process_upload(&req, &params, &file_content, &data.projects_dir) {
        Ok(result) => {
            let duration_ms = start_time.elapsed().as_millis() as u64;
            let mut context = HashMap::new();
            context.insert("version".to_string(), Value::String(result.version.clone()));
            context.insert("duration_ms".to_string(), Value::from(duration_ms));
            context.insert("status_code".to_string(), Value::from(200));
            context.insert("md5".to_string(), Value::String(result.md5.clone()));

            log_write_with_context(
                &format!(
                    "UPLOAD_COMPLETE status=200 duration_ms={} version={} md5={}",
                    duration_ms, result.version, result.md5
                ),
                "UPDATE",
                Some(context),
                Some(client_ip.clone()),
            )
            .await;

            let base_url = utils::url::get_base_url(&req);
            let download_url =
                utils::url::generate_active_version_url(&base_url, &params.project_name);

            HttpResponse::Ok().json(json!({
                "status": "success",
                "message": result.message,
                "md5": result.md5,
                "download_url": download_url,
                "version": result.version
            }))
        }
        Err(e) => {
            let _ = log_write_with_context(
                &format!("UPLOAD_PROCESS_ERROR error={:?}", e),
                "ERROR",
                None,
                Some(client_ip),
            )
            .await;
            match e {
                UploadError::InvalidFile => {
                    HttpResponse::BadRequest().json(json!({"error": "无效的文件格式"}))
                }
                UploadError::InvalidVersion => {
                    HttpResponse::BadRequest().json(json!({"error": "无效的版本号"}))
                }
                UploadError::InvalidHash => {
                    HttpResponse::BadRequest().json(json!({"error": "文件哈希校验失败"}))
                }
                UploadError::FileTooLarge => {
                    HttpResponse::PayloadTooLarge().json(json!({"error": "文件大小超过限制"}))
                }
                UploadError::StorageFull => {
                    HttpResponse::InsufficientStorage().json(json!({"error": "存储空间不足"}))
                }
                UploadError::TooManyVersions(_, max) => {
                                HttpResponse::Conflict().json(json!({
                                    "status": "too_many_versions",
                                    "max": max,
                                    "message": format!("版本数量已达上限({}个)，请先删除旧版本再上传", max),
                                    "solution": "请调用DELETE /api/projects/{project}/versions/{version}接口删除旧版本"
                                }))
                            }
                UploadError::ProjectTypeMismatch { existing, upload } => {
                    HttpResponse::BadRequest().json(json!({
                        "error": "项目类型不匹配",
                        "existing_type": existing,
                        "upload_type": upload,
                        "message": format!("现有项目类型为 {}，但上传类型为 {}，请确保类型一致", existing, upload)
                    }))
                }
                UploadError::VersionChangeRequiresConfirmation => {
                    let config = ProjectConfig::load(&params.project_name, &data.projects_dir)
                        .unwrap_or_default();
                    let is_downgrade = compare_versions(
                        &params.version,
                        &config.current_version,
                        UpdateScenario::UploadUpdate,
                    ) == VersionChange::Downgrade;
                    let change_type = if is_downgrade { "降级" } else { "更新" };
                    let change_icon = if is_downgrade { "⚠️" } else { "🔄" };

                    HttpResponse::Conflict().json(json!({
                        "status": "confirmation_required",
                        "projectName": params.project_name,
                        "existingVersion": config.current_version,
                        "newVersion": params.version,
                        "versionWarning": format!("{} 版本{}：从v{}到v{}",
                            change_icon, change_type,
                            config.current_version, params.version
                        ),
                        "isDowngrade": is_downgrade,
                        "solution": "请添加confirmReplace=true参数确认替换"
                    }))
                }
                _ => HttpResponse::InternalServerError().json(json!({"error": "文件上传失败"})),
            }
        }
    }
}

pub async fn download(
    path: web::Path<(String, String)>,
    data: web::Data<AppState>,
    req: actix_web::HttpRequest,
) -> actix_web::Result<actix_files::NamedFile> {
    let client_ip = get_client_ip(&req);
    let (project, file_name) = path.into_inner();
    let start_time = std::time::Instant::now();

    log_write_with_context(
        &format!(
            "DOWNLOAD_REQUEST_START project={} file={}",
            project, file_name
        ),
        "DOWNLOAD",
        None,
        Some(client_ip.clone()),
    )
    .await;

    let validation = match validator::validate_download(&project, &file_name, &data).await {
        Ok(v) => v,
        Err(e) => {
            log_write_with_context(
                &format!(
                    "DOWNLOAD_VALIDATION_FAILED project={} file={} error={:?} ip={}",
                    project, file_name, e, client_ip
                ),
                "ERROR",
                None,
                Some(client_ip.clone()),
            )
            .await;
            return Err(match e {
                DownloadError::ProjectNotFound => actix_web::error::ErrorNotFound("项目不存在"),
                DownloadError::ProjectDisabled => actix_web::error::ErrorNotFound("项目已禁用"),
                DownloadError::VersionNotFound => actix_web::error::ErrorNotFound("版本信息缺失"),
                _ => actix_web::error::ErrorInternalServerError("下载验证失败"),
            });
        }
    };

    match processor::process_download(validation, &data).await {
        Ok(file) => {
            let duration_ms = start_time.elapsed().as_millis();
            let mut context = HashMap::new();
            context.insert("project".to_string(), Value::String(project.clone()));
            context.insert("file".to_string(), Value::String(file_name.clone()));
            context.insert("duration_ms".to_string(), Value::from(duration_ms as u64));
            context.insert("status_code".to_string(), Value::from(200));

            log_write_with_context(
                &format!(
                    "DOWNLOAD_REQUEST_COMPLETE status=200 duration_ms={}",
                    duration_ms
                ),
                "DOWNLOAD",
                Some(context),
                Some(client_ip.clone()),
            )
            .await;
            Ok(file)
        }
        Err(e) => {
            let _ = log_write_with_context(
                &format!(
                    "DOWNLOAD_PROCESS_ERROR project={} file={} error={}",
                    project, file_name, e
                ),
                "ERROR",
                None,
                Some(client_ip),
            )
            .await;
            Err(match e {
                DownloadError::NotFound => actix_web::error::ErrorNotFound("文件不存在"),
                DownloadError::HashMismatch => {
                    actix_web::error::ErrorInternalServerError("文件校验失败")
                }
                _ => actix_web::error::ErrorInternalServerError("文件处理失败"),
            })
        }
    }
}

pub async fn get_versions(
    query: web::Query<HashMap<String, String>>,
    data: web::Data<AppState>,
) -> HttpResponse {
    let project = match query.get("project") {
        Some(p) => p,
        None => return HttpResponse::BadRequest().json(json!({"error": "缺少project参数"})),
    };

    let config_path = data.projects_dir.join(format!("{}.json", project));

    let config = match fs::read_to_string(&config_path) {
        Ok(content) => match serde_json::from_str::<ProjectConfig>(&content) {
            Ok(config) => config,
            Err(_e) => {
                return HttpResponse::InternalServerError()
                    .json(json!({"error": "解析项目配置失败"}));
            }
        },
        Err(_e) => {
            return HttpResponse::NotFound().json(json!({"error": "项目不存在或配置无效"}));
        }
    };

    let first_upload = config.first_upload_time.parse::<i64>().unwrap_or_else(|_| {
        config.versions.first().map_or(0, |v| {
            if v.upload_time > 0 {
                v.upload_time
            } else {
                v.upload_time_rfc3339.parse::<i64>().unwrap_or(0)
            }
        })
    });

    let uptime = if first_upload > 0 {
        let duration = chrono::Utc::now().timestamp() - first_upload;
        if duration > 0 {
            format!(
                "{}天{}小时{}分钟",
                duration / 86400,
                (duration % 86400) / 3600,
                (duration % 3600) / 60
            )
        } else {
            "刚刚".to_string()
        }
    } else {
        "未知".to_string()
    };

    HttpResponse::Ok().json(json!({
        "versions": config.versions,
        "uptime": uptime,
        "status": if config.enabled { "active" } else { "disabled" },
        "first_upload_time": first_upload,
        "project_type": config.settings.project_type
    }))
}

pub async fn switch_version(
    query: web::Query<HashMap<String, String>>,
    data: web::Data<AppState>,
) -> HttpResponse {
    let project = match query.get("project") {
        Some(p) => p,
        None => return HttpResponse::BadRequest().json(json!({"error": "缺少project参数"})),
    };
    let version = match query.get("version") {
        Some(v) => v,
        None => return HttpResponse::BadRequest().json(json!({"error": "缺少version参数"})),
    };

    let manager = VersionManager::new(&project, &data.projects_dir);

    if let Err(e) = manager.version_exists(&version) {
        return HttpResponse::InternalServerError()
            .json(json!({"error": format!("检查版本失败: {}", e)}));
    }

    match manager.switch_version(&version) {
        Ok(_) => {
            let mut context = HashMap::new();
            context.insert("project".to_string(), Value::String(project.clone()));
            context.insert("version".to_string(), Value::String(version.clone()));

            log_write_with_context(
                &format!("VERSION_SWITCH project={} version={}", project, version),
                "WARN",
                Some(context),
                None,
            )
            .await;
            HttpResponse::Ok().json(json!({
                "status": "success",
                "message": format!("成功切换到版本 {}", version),
                "version": version
            }))
        }
        Err(VersionError::NotFound(_)) => {
            HttpResponse::NotFound().json(json!({"error": format!("版本 {} 不存在", version)}))
        }
        Err(VersionError::ActivationFailed { version: v, .. }) => {
            HttpResponse::BadRequest().json(json!({
                "error": format!("激活版本 {} 失败", v),
                "solution": "请检查版本文件是否存在"
            }))
        }
        Err(e) => HttpResponse::InternalServerError().json(json!({
            "error": format!("版本切换失败: {}", e)
        })),
    }
}

pub async fn rollback_version(
    query: web::Query<HashMap<String, String>>,
    data: web::Data<AppState>,
) -> HttpResponse {
    let project = match query.get("project") {
        Some(p) => p,
        None => return HttpResponse::BadRequest().json(json!({"error": "缺少project参数"})),
    };
    let version = match query.get("version") {
        Some(v) => v,
        None => return HttpResponse::BadRequest().json(json!({"error": "缺少version参数"})),
    };
    let manager = VersionManager::new(&project, &data.projects_dir);

    match manager.rollback_version(&version) {
        Ok(prev_version) => HttpResponse::Ok().json(json!({
            "status": "success",
            "message": format!("成功回滚到版本 {}", version),
            "previous_version": prev_version
        })),
        Err(VersionError::NotFound(_)) => {
            HttpResponse::NotFound().json(json!({"error": "指定版本不存在"}))
        }
        Err(VersionError::RollbackFailed(msg)) => {
            HttpResponse::BadRequest().json(json!({"error": msg}))
        }
        Err(_) => HttpResponse::InternalServerError().json(json!({"error": "回滚操作失败"})),
    }
}

pub async fn delete_version(
    query: web::Query<HashMap<String, String>>,
    data: web::Data<AppState>,
) -> HttpResponse {
    let project = match query.get("project") {
        Some(p) => p,
        None => return HttpResponse::BadRequest().json(json!({"error": "缺少project参数"})),
    };
    let version = match query.get("version") {
        Some(v) => v,
        None => return HttpResponse::BadRequest().json(json!({"error": "缺少version参数"})),
    };
    let manager = VersionManager::new(&project, &data.projects_dir);

    match manager.delete_version(&version) {
        Ok(_) => {
            let remaining = match manager.get_all_versions() {
                Ok(v) => v.len(),
                Err(_e) => 0,
            };

            let mut context = HashMap::new();
            context.insert("project".to_string(), Value::String(project.to_string()));
            context.insert("version".to_string(), Value::String(version.to_string()));

            log_write_with_context(
                &format!("VERSION_DELETED project={} version={}", project, version),
                "WARN",
                Some(context),
                None,
            )
            .await;
            HttpResponse::Ok().json(json!({
                "status": "success",
                "version": version,
                "remaining": remaining
            }))
        }
        Err(VersionError::Conflict(msg)) => {
            log_write_with_context(
                &format!(
                    "DELETE_VERSION_REFUSED project={} version={} reason={}",
                    project, version, msg
                ),
                "WARN",
                None,
                None,
            )
            .await;
            HttpResponse::BadRequest().json(json!({
                "status": "error",
                "errorType": "activeVersionProtection",
                "title": "操作被拒绝",
                "message": msg,
                "solution": "请先切换到其他版本再删除当前版本",
                "severity": "high"
            }))
        }
        Err(VersionError::NotFound(_)) => HttpResponse::NotFound().json(json!({
            "error": "版本不存在",
            "project": project,
            "version": version
        })),
        Err(e) => {
            log_write_with_context(
                &format!(
                    "DELETE_VERSION_FAILED project={} version={} error={:?}",
                    project, version, e
                ),
                "ERROR",
                None,
                None,
            )
            .await;
            HttpResponse::InternalServerError().json(json!({
                "error": "删除版本失败",
                "details": format!("{:?}", e),
                "project": project,
                "version": version
            }))
        }
    }
}

pub async fn cleanup_versions(
    query: web::Query<HashMap<String, String>>,
    data: web::Data<AppState>,
) -> HttpResponse {
    let project = match query.get("project") {
        Some(p) => p,
        None => return HttpResponse::BadRequest().json(json!({"error": "缺少project参数"})),
    };
    let keep = query.get("keep").and_then(|k| k.parse().ok()).unwrap_or(3);
    let manager = VersionManager::new(&project, &data.projects_dir);

    let mut context = HashMap::new();
    context.insert("project".to_string(), Value::String(project.to_string()));
    context.insert("keep_versions".to_string(), Value::from(keep as u64));

    log_write_with_context(
        &format!("CLEANUP_VERSIONS_START project={} keep={}", project, keep),
        "WARN",
        Some(context),
        None,
    )
    .await;

    match manager.cleanup_versions(keep) {
        Ok(deleted) => {
            let response = json!({
                "status": "success",
                "kept": keep,
                "deleted": deleted,
                "message": if deleted > 0 {
                    format!("已清理{}个旧版本", deleted)
                } else {
                    "无需清理".to_string()
                }
            });
            let mut context = HashMap::new();
            context.insert("project".to_string(), Value::String(project.to_string()));
            context.insert("kept_versions".to_string(), Value::from(keep as u64));
            context.insert("deleted_count".to_string(), Value::from(deleted as u64));

            log_write_with_context(
                &format!(
                    "CLEANUP_VERSIONS_COMPLETE project={} kept={} deleted={}",
                    project, keep, deleted
                ),
                "WARN",
                Some(context),
                None,
            )
            .await;
            HttpResponse::Ok().json(response)
        }
        Err(e) => {
            log_write_with_context(
                &format!("CLEANUP_VERSIONS_FAILED project={} error={}", project, e),
                "ERROR",
                None,
                None,
            )
            .await;
            HttpResponse::InternalServerError().json(json!({"error": "清理旧版本失败"}))
        }
    }
}

pub async fn set_project_status(
    query: web::Query<HashMap<String, String>>,
    data: web::Data<AppState>,
    req: actix_web::HttpRequest,
) -> HttpResponse {
    let project = match query.get("project") {
        Some(p) => p,
        None => return HttpResponse::BadRequest().json(json!({"error": "缺少project参数"})),
    };
    let active = query.get("status").map(|s| s == "true").unwrap_or(false);

    let manager = VersionManager::new(&project, &data.projects_dir);
    match manager.set_project_status(active) {
        Ok(_) => {
            log_write_with_context(
                &format!(
                    "PROJECT_STATUS_CHANGE project={} status={}",
                    project,
                    if active { "enabled" } else { "disabled" }
                ),
                "WARN",
                None,
                None,
            )
            .await;
            let client_ip = get_client_ip(&req).clone();
            log_write_with_context(
                &format!(
                    "PROJECT_STATUS_CHANGED_BY project={} status={} ip={}",
                    project,
                    if active { "enabled" } else { "disabled" },
                    client_ip
                ),
                "INFO",
                None,
                Some(client_ip),
            )
            .await;
            HttpResponse::Ok().json(json!({
                "status": "success",
                "active": active,
                "message": format!("项目已{}", if active { "启用" } else { "禁用" })
            }))
        }
        Err(VersionError::NotFound(_)) => {
            HttpResponse::NotFound().json(json!({"error": "项目不存在"}))
        }
        Err(e) => {
            log_write_with_context(
                &format!(
                    "PROJECT_STATUS_CHANGE_FAILED project={} error={}",
                    project, e
                ),
                "ERROR",
                None,
                None,
            )
            .await;
            HttpResponse::InternalServerError().json(json!({"error": "更新项目状态失败"}))
        }
    }
}

pub async fn delete_project(
    query: web::Query<HashMap<String, String>>,
    data: web::Data<AppState>,
) -> HttpResponse {
    let project = match query.get("project") {
        Some(p) => p,
        None => return HttpResponse::BadRequest().json(json!({"error": "缺少project参数"})),
    };

    let manager = VersionManager::new(&project, &data.projects_dir);
    match manager.delete_project() {
        Ok(_) => {
            // 从内存状态移除
            {
                let mut files = data.files.lock().unwrap();
                files.remove(&*project);
            }

            let mut context = HashMap::new();
            context.insert("project".to_string(), Value::String(project.clone()));

            log_write_with_context(
                &format!("PROJECT_DELETED project={}", project),
                "WARN",
                Some(context),
                None,
            )
            .await;
            HttpResponse::Ok().json(json!({
                "status": "success",
                "message": "项目已删除"
            }))
        }
        Err(VersionError::Conflict(msg)) => HttpResponse::BadRequest().json(json!({
            "status": "error",
            "error": "项目未禁用",
            "message": msg,
            "solution": "调用/projects/{project}/set_status/false接口禁用项目"
        })),
        Err(e) => {
            log_write_with_context(
                &format!("PROJECT_DELETE_FAILED project={} error={}", project, e),
                "ERROR",
                None,
                None,
            )
            .await;
            HttpResponse::InternalServerError().json(json!({"error": format!("删除失败: {}", e)}))
        }
    }
}

pub async fn get_log(query: web::Query<HashMap<String, String>>) -> HttpResponse {
    let level_filter = query.get("level").map(|s| s.to_uppercase());

    match LOGGER.read_logs(None, None) {
        Ok(all_lines) => {
            let filtered_lines = if let Some(level) = level_filter {
                all_lines
                    .into_iter()
                    .filter(|log_str| {
                        log_str
                            .to_uppercase()
                            .contains(&format!("\"level\":\"{}\"", level))
                    })
                    .collect()
            } else {
                all_lines
            };

            HttpResponse::Ok()
                .content_type("application/json")
                .append_header(("Access-Control-Allow-Origin", "*"))
                .append_header(("Access-Control-Allow-Methods", "GET, POST, OPTIONS"))
                .append_header((
                    "Access-Control-Allow-Headers",
                    "Content-Type, Authorization",
                ))
                .append_header(("Access-Control-Allow-Credentials", "true"))
                .json(json!({
                    "logs": filtered_lines,
                    "timestamp": chrono::Utc::now().to_rfc3339()
                }))
        }
        Err(LogError::Io(e)) => {
            let error_msg = match e.kind() {
                std::io::ErrorKind::NotFound => "日志文件不存在",
                std::io::ErrorKind::PermissionDenied => "无权限读取日志文件",
                _ => "读取日志文件时发生IO错误",
            };
            HttpResponse::InternalServerError().json(json!({
                "error": error_msg,
                "details": e.to_string()
            }))
        }
        Err(e) => HttpResponse::InternalServerError().json(json!({
            "error": "读取日志失败",
            "details": e.to_string(),
            "solution": "请检查日志系统配置"
        })),
    }
}

pub async fn clear_log() -> HttpResponse {
    let _lock = crate::utils::logger::LOG_LOCK.lock().unwrap();

    let log_path = match config::AppConfig::load() {
        Ok(cfg) => std::env::current_dir()
            .unwrap_or_else(|_| PathBuf::from("."))
            .join(&cfg.paths.base_dir)
            .join(&cfg.paths.logs_dir)
            .join("server.log"),
        Err(_) => PathBuf::from("api").join("logs").join("server.log"),
    };

    if let Err(e) = std::fs::create_dir_all(log_path.parent().unwrap()) {
        return HttpResponse::InternalServerError().json(json!({
            "error": format!("创建日志目录失败: {}", e)
        }));
    }

    match std::fs::write(&log_path, "") {
        Ok(_) => {
            if let Err(e) = LOGGER.reset_file_pointer() {
                return HttpResponse::InternalServerError().json(json!({
                    "error": format!("重置日志指针失败: {}", e)
                }));
            }
            match std::fs::metadata(&log_path) {
                Ok(meta) if meta.len() == 0 => HttpResponse::Ok().json(json!({
                    "status": "日志已清空",
                    "path": log_path.display().to_string()
                })),
                Ok(_) => HttpResponse::InternalServerError().json(json!({
                    "error": "日志文件未清空",
                    "solution": "请检查文件权限"
                })),
                Err(e) => HttpResponse::InternalServerError().json(json!({
                    "error": format!("验证日志文件失败: {}", e)
                })),
            }
        }
        Err(e) => HttpResponse::InternalServerError().json(json!({
            "error": format!("清空日志文件失败: {}", e)
        })),
    }
}

pub fn init_state_from_disk(state: &AppState) {
    log_startup_info();
    let _ = fs::create_dir_all(&state.projects_dir);

    {
        let mut files = state.files.lock().unwrap();
        files.clear();
    }

    match VersionManager::load_all_projects(&state.projects_dir) {
        Ok((projects, stats)) => {
            for (project, version) in projects {
                let mut files = state.files.lock().unwrap();
                files.insert(project.clone(), version.clone());
            }
            let _ = LOGGER.info(&format!(
                "初始化加载项目配置: 共 {} 个, 启用 {} 个, 成功加载 {} 个, 禁用 {} 个, 失败 {} 个",
                stats.total, stats.enabled, stats.loaded, stats.disabled, stats.failed
            ));
            log::info!(
                "初始化加载项目配置: 共 {} 个, 启用 {} 个, 成功加载 {} 个, 禁用 {} 个, 失败 {} 个",
                stats.total,
                stats.enabled,
                stats.loaded,
                stats.disabled,
                stats.failed
            );
        }
        Err(e) => {
            log_info(&format!("初始化加载项目配置失败: {}", e));
        }
    }
}

fn get_client_ip(req: &actix_web::HttpRequest) -> String {
    req.connection_info()
        .realip_remote_addr()
        .unwrap_or("unknown")
        .to_string()
}

use crate::utils::logger::{LogLevel, LogMeta, SimpleLogger};

pub(crate) static LOGGER: once_cell::sync::Lazy<SimpleLogger> = once_cell::sync::Lazy::new(|| {
    let config = config::AppConfig::load().unwrap_or_default();

    let current_dir = std::env::current_dir().unwrap_or_else(|_| PathBuf::from("."));
    let log_dir = current_dir
        .join(&config.paths.base_dir)
        .join(&config.paths.logs_dir);

    println!("尝试创建日志目录: {}", log_dir.display());

    if let Some(parent) = log_dir.parent() {
        println!("检查父目录: {}", parent.display());
        match fs::metadata(parent) {
            Ok(meta) => {
                println!("父目录权限: {:#?}", meta.permissions());
                if meta.permissions().readonly() {
                    panic!("父目录 {} 是只读的", parent.display());
                }
            }
            Err(e) => {
                println!("父目录不存在或无法访问: {}", e);
            }
        }
    }

    match fs::create_dir_all(&log_dir) {
        Ok(_) => println!("成功创建日志目录: {}", log_dir.display()),
        Err(e) => {
            println!("创建日志目录失败: {} (错误: {})", log_dir.display(), e);
            println!("当前工作目录: {:?}", std::env::current_dir());
            println!("请确保:");
            println!("1. 路径 {} 存在", log_dir.parent().unwrap().display());
            println!("2. 程序有在该路径创建目录的权限");
            panic!("无法创建日志目录 {}: {}", log_dir.display(), e);
        }
    }

    let log_path = log_dir.join("server.log");

    println!("日志文件路径: {}", log_path.display());

    if let Ok(metadata) = fs::metadata(&log_path) {
        if metadata.permissions().readonly() {
            panic!("日志文件 {} 是只读的", log_path.display());
        }
    } else {
        println!("日志文件不存在，将自动创建: {}", log_path.display());
    }

    println!(
        "当前构建模式: {}",
        if cfg!(debug_assertions) {
            "debug"
        } else {
            "release"
        }
    );
    let log_dir_str = log_dir.to_str().unwrap();
    println!("最终日志目录路径: {}", log_dir_str);
    println!("路径有效性检查: {}", log_dir.exists());
    println!(
        "路径可写性检查: {:?}",
        fs::metadata(&log_dir).map(|m| m.permissions().readonly())
    );

    let log_path = if cfg!(debug_assertions) {
        println!("DEBUG模式 - 使用相对路径: {}", log_dir_str);
        log_dir_str.to_string()
    } else {
        match log_dir.canonicalize() {
            Ok(abs_path) => {
                println!("RELEASE模式 - 使用绝对路径: {}", abs_path.display());
                abs_path.to_str().unwrap().to_string()
            }
            Err(e) => {
                println!(
                    "无法获取绝对路径，使用原始路径: {} (错误: {})",
                    log_dir.display(),
                    e
                );
                log_dir_str.to_string()
            }
        }
    };
    println!("最终使用的日志路径: {}", log_path);
    println!(
        "路径验证: exists={}, writable={}",
        log_dir.exists(),
        fs::metadata(&log_dir)
            .map(|m| !m.permissions().readonly())
            .unwrap_or(false)
    );

    let clean_path = log_path.trim_end_matches('/');
    println!("清理后的日志路径: {}", clean_path);

    let path_buf = PathBuf::from(clean_path);
    println!(
        "转换后的路径验证: exists={}, writable={}",
        path_buf.exists(),
        fs::metadata(&path_buf)
            .map(|m| !m.permissions().readonly())
            .unwrap_or(false)
    );

    SimpleLogger::new(clean_path, LogLevel::Info).unwrap_or_else(|e| {
        println!("日志初始化失败详情:");
        println!("- 原始路径: {}", log_path);
        println!("- 清理后路径: {}", clean_path);
        println!("- 路径存在: {}", path_buf.exists());
        println!(
            "- 路径可写: {}",
            fs::metadata(&path_buf)
                .map(|m| !m.permissions().readonly())
                .unwrap_or(false)
        );
        println!("- 错误类型: {}", e);
        println!("- 当前工作目录: {:?}", std::env::current_dir());
        panic!("无法初始化日志: {}", e)
    })
});

async fn log_write_with_context(
    message: &str,
    level: &str,
    context: Option<HashMap<String, Value>>,
    client_ip: Option<String>,
) {
    let log_level = match level.to_lowercase().as_str() {
        "critical" => LogLevel::Critical,
        "error" => LogLevel::Error,
        "warn" => LogLevel::Warn,
        "info" => LogLevel::Info,
        "request" => LogLevel::Request,
        "update" => LogLevel::Update,
        "download" => LogLevel::Download,
        _ => LogLevel::Info,
    };

    let mut meta = LogMeta {
        client_ip,
        project: None,
        request_id: None,
        method: None,
        path: None,
        status_code: None,
        duration_ms: None,
        user_agent: None,
    };

    if let Some(ctx) = context {
        meta.project = ctx
            .get("project")
            .and_then(|v| v.as_str().map(|s| s.to_string()));
        meta.request_id = ctx
            .get("request_id")
            .and_then(|v| v.as_str().map(|s| s.to_string()));
        meta.method = ctx
            .get("method")
            .and_then(|v| v.as_str().map(|s| s.to_string()));
        meta.path = ctx
            .get("path")
            .and_then(|v| v.as_str().map(|s| s.to_string()));
    }

    let result = match log_level {
        LogLevel::Critical => LOGGER.error(message),
        LogLevel::Error => LOGGER.error(message),
        LogLevel::Warn => LOGGER.warn(message),
        LogLevel::Info => LOGGER.info(message),
        LogLevel::Request => LOGGER.request(message, meta),
        LogLevel::Update => LOGGER.update(message, meta),
        LogLevel::Download => LOGGER.download(message, meta),
    };

    if let Err(e) = result {
        eprintln!("Failed to write log: {}", e);
    }
}

pub fn cleanup_temp_files() {
    let state = AppState::default();
    let projects_dir = state.projects_dir;

    if let Ok(entries) = fs::read_dir(&projects_dir) {
        for entry in entries.flatten() {
            let path = entry.path();
            if let Some(file_name) = path.file_name().and_then(|s| s.to_str()) {
                if file_name.starts_with("upload_") && file_name.ends_with(".iec") {
                    let _ = fs::remove_file(&path);
                    log_info(&format!("清理临时上传文件: {}", path.display()));
                }
            }
        }
    }
}

pub async fn download_latest(
    path: web::Path<String>,
    data: web::Data<AppState>,
    req: actix_web::HttpRequest,
) -> actix_web::Result<HttpResponse> {
    let client_ip = get_client_ip(&req);
    let project = path.into_inner();
    let start_time = std::time::Instant::now();

    let validation = match validator::validate_download(&project, "", &data).await {
        Ok(v) => v,
        Err(e) => {
            log_write_with_context(
                &format!("DOWNLOAD_LATEST_ERROR project={} error={}", project, e),
                "ERROR",
                None,
                Some(client_ip.clone()),
            )
            .await;
            return Err(match e {
                DownloadError::ProjectNotFound => actix_web::error::ErrorNotFound("项目不存在"),
                DownloadError::ProjectDisabled => actix_web::error::ErrorNotFound("项目已禁用"),
                DownloadError::VersionNotFound => actix_web::error::ErrorNotFound("版本信息缺失"),
                DownloadError::NotFound => actix_web::error::ErrorNotFound("文件不存在"),
                _ => actix_web::error::ErrorInternalServerError("下载验证失败"),
            });
        }
    };

    let file_path = PathBuf::from(&validation.file_path);
    if !file_path.exists() {
        log_write_with_context(
            &format!("DOWNLOAD_FILE_NOT_FOUND path={}", file_path.display()),
            "ERROR",
            None,
            Some(client_ip.clone()),
        )
        .await;
        return Err(actix_web::error::ErrorNotFound(format!(
            "文件不存在: {}",
            file_path.display()
        )));
    }
    if fs::metadata(&file_path).is_err() {
        log_write_with_context(
            &format!("DOWNLOAD_FILE_UNREADABLE path={}", file_path.display()),
            "ERROR",
            None,
            Some(client_ip.clone()),
        )
        .await;
        return Err(actix_web::error::ErrorInternalServerError(format!(
            "文件无法访问: {}",
            file_path.display()
        )));
    }

    let result = {
        let mut concurrent = data.concurrent_downloads.lock().unwrap();
        if *concurrent >= MAX_CONCURRENT_DOWNLOADS {
            log_write_with_context(
                &format!(
                    "DOWNLOAD_LATEST_REJECTED project={} reason=concurrent_limit",
                    project
                ),
                "WARN",
                None,
                Some(client_ip.clone()),
            )
            .await;
            return Err(actix_web::error::ErrorTooManyRequests("并发下载数达到上限"));
        }
        *concurrent += 1;

        log_write_with_context(
            &format!("DOWNLOAD_LATEST_REQUEST_START project={}", project),
            "DOWNLOAD",
            None,
            Some(client_ip.clone()),
        )
        .await;

        let result = processor::process_download(validation, &data).await;

        match &result {
            Ok(_file) => {
                let duration_ms = start_time.elapsed().as_millis();
                let mut context = HashMap::new();
                context.insert("project".to_string(), Value::String(project.clone()));
                context.insert("duration_ms".to_string(), Value::from(duration_ms as u64));
                context.insert("status_code".to_string(), Value::from(200));

                log_write_with_context(
                    &format!(
                        "DOWNLOAD_LATEST_REQUEST_COMPLETE status=200 duration_ms={}",
                        duration_ms
                    ),
                    "DOWNLOAD",
                    Some(context),
                    Some(client_ip.clone()),
                )
                .await;
            }
            Err(e) => {
                log_write_with_context(
                    &format!("DOWNLOAD_LATEST_FAILED project={} error={}", project, e),
                    "ERROR",
                    None,
                    Some(client_ip.clone()),
                )
                .await;
            }
        }
        *concurrent -= 1;
        result
    };

    match result {
        Ok(file) => Ok(file.into_response(&req)),
        Err(e) => Err(match e {
            DownloadError::NotFound => actix_web::error::ErrorNotFound("文件不存在"),
            DownloadError::HashMismatch => {
                actix_web::error::ErrorInternalServerError("文件校验失败")
            }
            _ => actix_web::error::ErrorInternalServerError("文件处理失败"),
        }),
    }
}
