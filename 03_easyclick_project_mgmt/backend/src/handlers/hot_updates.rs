/*! 
  * EC Project Manager - 热更新请求处理器模块
  * 
  * @author 老鬼 <1156346325@qq.com>
  * @官网: https://junjie.laoguicom.top
  * @开源地址: https://gitee.com/Mr_laogui/easy-click-project-management
  * @version 1.0.0
  * @license MIT
  * @copyright (c) 2025 EC Project Manager
  * @description 处理热更新相关的HTTP请求
  *  - 检查上传版本
  *  - 上传热更新文件
  *  - 查询热更新列表
  *  - 启用/禁用版本
  *  - 检查更新
  *  - 下载热更新文件
  *  - 删除热更新版本
  * 
  * 本项目遵循MIT开源协议，您可以自由使用、修改和分发本代码，但请保留上述版权信息。
  */

use salvo::prelude::*;
use crate::services::hot_update::HotUpdateService;
use std::fs;
use std::path::Path;

#[handler]
pub async fn check_upload(
    req: &mut Request,
    res: &mut Response,
) {
    let pool = crate::db::get_pool();
    let id = req.param::<String>("id").unwrap();
    let version = req.query("version");

    if version.is_none() || version.as_deref().map_or(false, |s: &str| s.is_empty()) {
        res.status_code(StatusCode::BAD_REQUEST);
        res.render(Json(serde_json::json!({ "error": "version parameter required" })));
        return;
    }

    let version = version.map(|s: &str| s.to_string()).unwrap();

    match HotUpdateService::check_upload(&pool, &id, &version).await {
        Ok(result) => res.render(Json(result)),
        Err(e) => {
            res.status_code(StatusCode::INTERNAL_SERVER_ERROR);
            res.render(Json(serde_json::json!({ "error": e.to_string() })));
        }
    }
}

#[handler]
pub async fn upload_update(
    req: &mut Request,
    res: &mut Response,
) {
    let pool = crate::db::get_pool();
    let id = req.param::<String>("id").unwrap();
    let form_data = req.form_data().await.unwrap();
    
    let version = form_data.fields.get("version").unwrap().clone();
    let md5 = form_data.fields.get("md5").cloned();
    let dialog = form_data.fields.get("dialog").and_then(|v| v.parse::<bool>().ok()).unwrap_or(true);
    let msg = form_data.fields.get("msg").cloned();
    let force = form_data.fields.get("force").and_then(|v| v.parse::<bool>().ok()).unwrap_or(false);
    let download_timeout = form_data.fields.get("download_timeout").and_then(|v| v.parse::<i32>().ok()).unwrap_or(300);
    let confirmed = form_data.fields.get("confirmed").and_then(|v| v.parse::<bool>().ok()).unwrap_or(false);

    let file = form_data.files.get("file").unwrap();
    let file_name = file.name().unwrap().to_string();

    if !file_name.ends_with(".iec") {
        res.status_code(StatusCode::BAD_REQUEST);
        res.render(Json(serde_json::json!({ "error": "only .iec files are allowed" })));
        return;
    }

    let file_data = std::fs::read(file.path()).unwrap();

    match HotUpdateService::upload(&pool, &id, version, file_data, md5, dialog, msg, force, download_timeout, confirmed).await {
        Ok(update) => res.render(Json(update)),
        Err(e) => {
            res.status_code(StatusCode::INTERNAL_SERVER_ERROR);
            res.render(Json(serde_json::json!({ "error": e.to_string() })));
        }
    }
}

#[handler]
pub async fn list_updates(
    req: &mut Request,
    res: &mut Response,
) {
    let pool = crate::db::get_pool();
    let id = req.param::<String>("id").unwrap();
    let search_term = req.query("version").map(|s: &str| s.to_string());

    match HotUpdateService::list(&pool, &id, search_term).await {
        Ok(updates) => res.render(Json(updates)),
        Err(e) => {
            res.status_code(StatusCode::INTERNAL_SERVER_ERROR);
            res.render(Json(serde_json::json!({ "error": e.to_string() })));
        }
    }
}

#[handler]
pub async fn enable_version(
    req: &mut Request,
    res: &mut Response,
) {
    let pool = crate::db::get_pool();
    let id = req.param::<String>("id").unwrap();
    let data: serde_json::Value = req.parse_json().await.unwrap();
    let version_id = data["version_id"].as_str().unwrap();

    match HotUpdateService::enable(&pool, &id, version_id).await {
        Ok(update) => res.render(Json(update)),
        Err(e) => {
            res.status_code(StatusCode::INTERNAL_SERVER_ERROR);
            res.render(Json(serde_json::json!({ "error": e.to_string() })));
        }
    }
}

#[handler]
pub async fn check_update(
    req: &mut Request,
    res: &mut Response,
) {
    let pool = crate::db::get_pool();
    let id = req.param::<String>("id").unwrap();
    let client_version = req.query("version").map(|s: &str| s.to_string());

    match HotUpdateService::get_enabled(&pool, &id, client_version).await {
        Ok(Some(update)) => {
            let msg_content = update.msg.as_deref().unwrap_or("");
            let is_no_update = msg_content.contains("已是最新版本") || msg_content.contains("无需更新");
            
            if is_no_update {
                res.render(Json(serde_json::json!({
                    "version": update.version,
                    "msg": update.msg
                })));
            } else {
                let host = match req.header::<String>("host") {
                    Some(h) => h,
                    None => "localhost:8080".to_string(),
                };
                let download_url = format!("http://{}/api/projects/{}/version/{}/download", host, id, update.version);
                res.render(Json(serde_json::json!({
                    "download_url": download_url,
                    "version": update.version,
                    "dialog": update.dialog,
                    "msg": update.msg,
                    "force": update.force,
                    "md5": update.md5,
                    "download_timeout": update.download_timeout,
                    "version_id": update.id,
                    "project_id": id
                })));
            }
        }
        Ok(None) => {
            res.status_code(StatusCode::NOT_FOUND);
            res.render(Json(serde_json::json!({ "error": "No enabled update found" })));
        }
        Err(e) => {
            res.status_code(StatusCode::INTERNAL_SERVER_ERROR);
            res.render(Json(serde_json::json!({ "error": e.to_string() })));
        }
    }
}

#[handler]
pub async fn download_update(
    req: &mut Request,
    res: &mut Response,
) {
    let pool = crate::db::get_pool();
    let _project_id = req.param::<String>("id").unwrap();
    let version_id = req.param::<String>("version_id").unwrap();

    match HotUpdateService::get(&pool, &version_id).await {
        Ok(update) => {
            let file_data = match fs::read(&update.file_path) {
                Ok(data) => data,
                Err(e) => {
                    res.status_code(StatusCode::INTERNAL_SERVER_ERROR);
                    res.render(Json(serde_json::json!({ "error": format!("Failed to read file: {}", e) })));
                    return;
                }
            };
            let file_name = Path::new(&update.file_path)
                .file_name()
                .and_then(|n| n.to_str())
                .unwrap_or("update.iec");

            res.headers_mut().insert("Content-Disposition", format!("attachment; filename=\"{}\"", file_name).parse().unwrap());
            res.headers_mut().insert("Content-Type", "application/octet-stream".parse().unwrap());
            let _ = res.write_body(file_data);
        }
        Err(e) => {
            res.status_code(StatusCode::NOT_FOUND);
            res.render(Json(serde_json::json!({ "error": e.to_string() })));
        }
    }
}

#[handler]
pub async fn download_update_by_version(
    req: &mut Request,
    res: &mut Response,
) {
    let pool = crate::db::get_pool();
    let project_id = req.param::<String>("id").unwrap();
    let version = req.param::<String>("version").unwrap();

    match HotUpdateService::get_by_version(&pool, &project_id, &version).await {
        Ok(update) => {
            let file_data = match fs::read(&update.file_path) {
                Ok(data) => data,
                Err(e) => {
                    res.status_code(StatusCode::INTERNAL_SERVER_ERROR);
                    res.render(Json(serde_json::json!({ "error": format!("Failed to read file: {}", e) })));
                    return;
                }
            };
            let file_name = Path::new(&update.file_path)
                .file_name()
                .and_then(|n| n.to_str())
                .unwrap_or("update.iec");

            res.headers_mut().insert("Content-Disposition", format!("attachment; filename=\"{}\"", file_name).parse().unwrap());
            res.headers_mut().insert("Content-Type", "application/octet-stream".parse().unwrap());
            let _ = res.write_body(file_data);
        }
        Err(e) => {
            res.status_code(StatusCode::NOT_FOUND);
            res.render(Json(serde_json::json!({ "error": e.to_string() })));
        }
    }
}

#[handler]
pub async fn delete_update(
    req: &mut Request,
    res: &mut Response,
) {
    let pool = crate::db::get_pool();
    let id = req.param::<String>("id").unwrap();
    let version_id = req.param::<String>("version_id").unwrap();

    match HotUpdateService::delete(&pool, &id, &version_id).await {
        Ok(_) => res.render(Json(serde_json::json!({ "message": "Version deleted" }))),
        Err(e) => {
            res.status_code(StatusCode::INTERNAL_SERVER_ERROR);
            res.render(Json(serde_json::json!({ "error": e.to_string() })));
        }
    }
}
