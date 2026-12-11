/*! 
  * EC Project Manager - 项目请求处理器模块
  * 
  * @author 老鬼 <1156346325@qq.com>
  * @官网: https://junjie.laoguicom.top
  * @开源地址: https://gitee.com/Mr_laogui/easy-click-project-management
  * @version 1.0.0
  * @license MIT
  * @copyright (c) 2025 EC Project Manager
  * @description 处理项目相关的HTTP请求
  *  - 创建项目
  *  - 查询项目列表
  *  - 查询项目详情
  *  - 更新项目信息
  *  - 删除项目
  *  - 获取项目统计
  *  - 获取仪表盘统计
  * 
  * 本项目遵循MIT开源协议，您可以自由使用、修改和分发本代码，但请保留上述版权信息。
  */

use salvo::prelude::*;
use crate::models::project::{NewProject, UpdateProject};
use crate::services::project::ProjectService;

#[handler]
pub async fn create_project(
    req: &mut Request,
    res: &mut Response,
) {
    let pool = crate::db::get_pool();
    let new_project_data: serde_json::Value = req.parse_json().await.unwrap();

    let new_project = NewProject {
        name: new_project_data["name"].as_str().unwrap().to_string(),
        platform: new_project_data["platform"].as_str().unwrap().to_string(),
    };

    match ProjectService::create(&pool, new_project).await {
        Ok(project) => res.render(Json(project)),
        Err(e) => {
            res.status_code(StatusCode::INTERNAL_SERVER_ERROR);
            res.render(Json(serde_json::json!({ "error": e.to_string() })));
        }
    }
}

#[handler]
pub async fn list_projects(
    req: &mut Request,
    res: &mut Response,
) {
    let pool = crate::db::get_pool();
    let search_term = req.query("name").map(|s: &str| s.to_string());

    match ProjectService::list(&pool, search_term).await {
        Ok(projects) => res.render(Json(projects)),
        Err(e) => {
            res.status_code(StatusCode::INTERNAL_SERVER_ERROR);
            res.render(Json(serde_json::json!({ "error": e.to_string() })));
        }
    }
}

#[handler]
pub async fn get_project(
    req: &mut Request,
    res: &mut Response,
) {
    let pool = crate::db::get_pool();
    let id = req.param::<String>("id").unwrap();

    match ProjectService::get(&pool, &id).await {
        Ok(project) => res.render(Json(project)),
        Err(e) => {
            res.status_code(StatusCode::NOT_FOUND);
            res.render(Json(serde_json::json!({ "error": e.to_string() })));
        }
    }
}

#[handler]
pub async fn get_project_stats(
    req: &mut Request,
    res: &mut Response,
) {
    let pool = crate::db::get_pool();
    let id = req.param::<String>("id").unwrap();

    match ProjectService::get_stats(&pool, &id).await {
        Ok(stats) => res.render(Json(stats)),
        Err(e) => {
            res.status_code(StatusCode::INTERNAL_SERVER_ERROR);
            res.render(Json(serde_json::json!({ "error": e.to_string() })));
        }
    }
}

#[handler]
pub async fn update_project(
    req: &mut Request,
    res: &mut Response,
) {
    let pool = crate::db::get_pool();
    let id = req.param::<String>("id").unwrap();
    let update_data: serde_json::Value = req.parse_json().await.unwrap();

    let update = UpdateProject {
        name: update_data.get("name").and_then(|v| v.as_str().map(|s| s.to_string())),
        status: update_data.get("status").and_then(|v| v.as_str().map(|s| s.to_string())),
    };

    match ProjectService::update(&pool, &id, update).await {
        Ok(project) => res.render(Json(project)),
        Err(e) => {
            res.status_code(StatusCode::INTERNAL_SERVER_ERROR);
            res.render(Json(serde_json::json!({ "error": e.to_string() })));
        }
    }
}

#[handler]
pub async fn delete_project(
    req: &mut Request,
    res: &mut Response,
) {
    let pool = crate::db::get_pool();
    let id = req.param::<String>("id").unwrap();

    match ProjectService::delete(&pool, &id).await {
        Ok(_) => res.render(Json(serde_json::json!({ "message": "Project deleted" }))),
        Err(e) => {
            res.status_code(StatusCode::INTERNAL_SERVER_ERROR);
            res.render(Json(serde_json::json!({ "error": e.to_string() })));
        }
    }
}

#[handler]
pub async fn get_dashboard_stats(
    res: &mut Response,
) {
    let pool = crate::db::get_pool();

    match ProjectService::get_dashboard_stats(&pool).await {
        Ok(stats) => res.render(Json(stats)),
        Err(e) => {
            res.status_code(StatusCode::INTERNAL_SERVER_ERROR);
            res.render(Json(serde_json::json!({ "error": e.to_string() })));
        }
    }
}
