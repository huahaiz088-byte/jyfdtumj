/*! 
  * EC Project Manager - Bug跟踪请求处理器模块
  * 
  * @author 老鬼 <1156346325@qq.com>
  * @官网: https://junjie.laoguicom.top
  * @开源地址: https://gitee.com/Mr_laogui/easy-click-project-management
  * @version 1.0.0
  * @license MIT
  * @copyright (c) 2025 EC Project Manager
  * @description 处理Bug跟踪相关的HTTP请求
  *  - 创建Bug
  *  - 查询Bug列表
  *  - 更新Bug信息
  *  - 更新Bug状态
  *  - 删除Bug
  *  - 下载Bug附件
  * 
  * 本项目遵循MIT开源协议，您可以自由使用、修改和分发本代码，但请保留上述版权信息。
  */

use salvo::prelude::*;
use crate::models::bug::{NewBug, UpdateBug};
use crate::services::bug::BugService;
use std::fs;
use std::path::Path;

#[handler]
pub async fn create_bug(
    req: &mut Request,
    res: &mut Response,
) {
    let pool = crate::db::get_pool();
    
    let id = match req.param::<String>("id") {
        Some(id) => id,
        None => {
            res.status_code(StatusCode::BAD_REQUEST);
            res.render(Json(serde_json::json!({ "error": "project id is required" })));
            return;
        }
    };
    
    let form_data = match req.form_data().await {
        Ok(data) => data,
        Err(e) => {
            res.status_code(StatusCode::BAD_REQUEST);
            res.render(Json(serde_json::json!({ "error": format!("failed to parse form data: {}", e) })));
            return;
        }
    };

    let title = match form_data.fields.get("title") {
        Some(t) => t.clone(),
        None => {
            res.status_code(StatusCode::BAD_REQUEST);
            res.render(Json(serde_json::json!({ "error": "title is required" })));
            return;
        }
    };
    
    let description = form_data.fields.get("description").cloned();
    let priority = form_data.fields.get("priority").cloned().unwrap_or("Medium".to_string());

    let file = match form_data.files.get("file") {
        Some(f) => f,
        None => {
            res.status_code(StatusCode::BAD_REQUEST);
            res.render(Json(serde_json::json!({ "error": "file is required" })));
            return;
        }
    };
    
    let file_name = match file.name() {
        Some(name) => name.to_string(),
        None => {
            res.status_code(StatusCode::BAD_REQUEST);
            res.render(Json(serde_json::json!({ "error": "file name is required" })));
            return;
        }
    };

    if !file_name.ends_with(".zip") {
        res.status_code(StatusCode::BAD_REQUEST);
        res.render(Json(serde_json::json!({ "error": "only .zip files are allowed" })));
        return;
    }

    let file_data = match std::fs::read(file.path()) {
        Ok(data) => data,
        Err(e) => {
            res.status_code(StatusCode::INTERNAL_SERVER_ERROR);
            res.render(Json(serde_json::json!({ "error": format!("failed to read file: {}", e) })));
            return;
        }
    };

    let new_bug = NewBug {
        title,
        description,
        priority,
    };

    match BugService::create(&pool, id, new_bug, Some(file_data)).await {
        Ok(bug) => res.render(Json(bug)),
        Err(e) => {
            res.status_code(StatusCode::INTERNAL_SERVER_ERROR);
            res.render(Json(serde_json::json!({ "error": e.to_string() })));
        }
    }
}

#[handler]
pub async fn list_bugs(
    req: &mut Request,
    res: &mut Response,
) {
    let pool = crate::db::get_pool();
    
    let id = match req.param::<String>("id") {
        Some(id) => id,
        None => {
            res.status_code(StatusCode::BAD_REQUEST);
            res.render(Json(serde_json::json!({ "error": "project id is required" })));
            return;
        }
    };
    
    let search_term = req.query("search")
        .map(|s: &str| s.to_string())
        .filter(|s| !s.is_empty());
    let status_filter = req.query("status")
        .map(|s: &str| s.to_string())
        .filter(|s| !s.is_empty());

    match BugService::list(&pool, &id, search_term, status_filter).await {
        Ok(bugs) => res.render(Json(bugs)),
        Err(e) => {
            res.status_code(StatusCode::INTERNAL_SERVER_ERROR);
            res.render(Json(serde_json::json!({ "error": e.to_string() })));
        }
    }
}

#[handler]
pub async fn update_bug(
    req: &mut Request,
    res: &mut Response,
) {
    let pool = crate::db::get_pool();
    
    let bug_id = match req.param::<String>("id") {
        Some(id) => id,
        None => {
            res.status_code(StatusCode::BAD_REQUEST);
            res.render(Json(serde_json::json!({ "error": "bug id is required" })));
            return;
        }
    };
    
    let update_data: serde_json::Value = match req.parse_json().await {
        Ok(json) => json,
        Err(e) => {
            res.status_code(StatusCode::BAD_REQUEST);
            res.render(Json(serde_json::json!({ "error": format!("failed to parse JSON: {}", e) })));
            return;
        }
    };

    let update = UpdateBug {
        title: update_data.get("title").and_then(|v| v.as_str().map(|s| s.to_string())),
        description: update_data.get("description").and_then(|v| v.as_str().map(|s| s.to_string())),
        priority: update_data.get("priority").and_then(|v| v.as_str().map(|s| s.to_string())),
    };

    match BugService::update(&pool, &bug_id, update).await {
        Ok(bug) => res.render(Json(bug)),
        Err(e) => {
            res.status_code(StatusCode::INTERNAL_SERVER_ERROR);
            res.render(Json(serde_json::json!({ "error": e.to_string() })));
        }
    }
}

#[handler]
pub async fn update_bug_status(
    req: &mut Request,
    res: &mut Response,
) {
    let pool = crate::db::get_pool();
    
    let bug_id = match req.param::<String>("id") {
        Some(id) => id,
        None => {
            res.status_code(StatusCode::BAD_REQUEST);
            res.render(Json(serde_json::json!({ "error": "bug id is required" })));
            return;
        }
    };
    
    let data: serde_json::Value = match req.parse_json().await {
        Ok(json) => json,
        Err(e) => {
            res.status_code(StatusCode::BAD_REQUEST);
            res.render(Json(serde_json::json!({ "error": format!("failed to parse JSON: {}", e) })));
            return;
        }
    };
    
    let new_status = match data["status"].as_str() {
        Some(status) => status.to_string(),
        None => {
            res.status_code(StatusCode::BAD_REQUEST);
            res.render(Json(serde_json::json!({ "error": "status field is required" })));
            return;
        }
    };

    match BugService::update_status(&pool, &bug_id, new_status).await {
        Ok(bug) => res.render(Json(bug)),
        Err(e) => {
            res.status_code(StatusCode::INTERNAL_SERVER_ERROR);
            res.render(Json(serde_json::json!({ "error": e.to_string() })));
        }
    }
}

#[handler]
pub async fn delete_bug(
    req: &mut Request,
    res: &mut Response,
) {
    let pool = crate::db::get_pool();
    
    let bug_id = match req.param::<String>("id") {
        Some(id) => id,
        None => {
            res.status_code(StatusCode::BAD_REQUEST);
            res.render(Json(serde_json::json!({ "error": "bug id is required" })));
            return;
        }
    };

    match BugService::delete(&pool, &bug_id).await {
        Ok(_) => res.render(Json(serde_json::json!({ "message": "Bug deleted" }))),
        Err(e) => {
            res.status_code(StatusCode::INTERNAL_SERVER_ERROR);
            res.render(Json(serde_json::json!({ "error": e.to_string() })));
        }
    }
}

#[handler]
pub async fn download_bug_attachment(
    req: &mut Request,
    res: &mut Response,
) {
    let pool = crate::db::get_pool();
    
    let _project_id = match req.param::<String>("project_id") {
        Some(id) => id,
        None => {
            res.status_code(StatusCode::BAD_REQUEST);
            res.render(Json(serde_json::json!({ "error": "project id is required" })));
            return;
        }
    };
    
    let bug_id = match req.param::<String>("bug_id") {
        Some(id) => id,
        None => {
            res.status_code(StatusCode::BAD_REQUEST);
            res.render(Json(serde_json::json!({ "error": "bug id is required" })));
            return;
        }
    };

    match BugService::get(&pool, &bug_id).await {
        Ok(bug) => {
            let file_data = match fs::read(&bug.file_path) {
                Ok(data) => data,
                Err(e) => {
                    res.status_code(StatusCode::INTERNAL_SERVER_ERROR);
                    res.render(Json(serde_json::json!({ "error": format!("failed to read file: {}", e) })));
                    return;
                }
            };
            
            let file_name = match Path::new(&bug.file_path).file_name() {
                Some(name) => match name.to_str() {
                    Some(s) => s.to_string(),
                    None => {
                        res.status_code(StatusCode::INTERNAL_SERVER_ERROR);
                        res.render(Json(serde_json::json!({ "error": "invalid file name" })));
                        return;
                    }
                },
                None => {
                    res.status_code(StatusCode::INTERNAL_SERVER_ERROR);
                    res.render(Json(serde_json::json!({ "error": "file name not found" })));
                    return;
                }
            };

            let content_disposition = format!("attachment; filename=\"{}\"", file_name);
            let content_type = "application/zip";
            
            let content_disposition_header = match content_disposition.parse() {
                Ok(header) => header,
                Err(e) => {
                    res.status_code(StatusCode::INTERNAL_SERVER_ERROR);
                    res.render(Json(serde_json::json!({ "error": format!("failed to parse Content-Disposition: {}", e) })));
                    return;
                }
            };
            
            let content_type_header = match content_type.parse() {
                Ok(header) => header,
                Err(e) => {
                    res.status_code(StatusCode::INTERNAL_SERVER_ERROR);
                    res.render(Json(serde_json::json!({ "error": format!("failed to parse Content-Type: {}", e) })));
                    return;
                }
            };
            
            res.headers_mut().insert("Content-Disposition", content_disposition_header);
            res.headers_mut().insert("Content-Type", content_type_header);
            
            let _ = res.write_body(file_data);
        }
        Err(e) => {
            res.status_code(StatusCode::NOT_FOUND);
            res.render(Json(serde_json::json!({ "error": e.to_string() })));
        }
    }
}
