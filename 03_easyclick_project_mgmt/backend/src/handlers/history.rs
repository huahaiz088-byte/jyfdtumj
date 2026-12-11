/*! 
  * EC Project Manager - 操作历史请求处理器模块
  * 
  * @author 老鬼 <1156346325@qq.com>
  * @官网: https://junjie.laoguicom.top
  * @开源地址: https://gitee.com/Mr_laogui/easy-click-project-management
  * @version 1.0.0
  * @license MIT
  * @copyright (c) 2025 EC Project Manager
  * @description 处理操作历史相关的HTTP请求
  *  - 创建操作历史记录
  *  - 查询操作历史列表
  *  - 删除操作历史记录
  * 
  * 本项目遵循MIT开源协议，您可以自由使用、修改和分发本代码，但请保留上述版权信息。
  */

use salvo::prelude::*;
use crate::models::history::{NewOperationHistory};
use crate::services::history::HistoryService;

#[handler]
pub async fn create_history(
    req: &mut Request,
    res: &mut Response,
) {
    let pool = crate::db::get_pool();
    let id = req.param::<String>("id").unwrap();
    let new_history_data: serde_json::Value = req.parse_json().await.unwrap();

    let new_history = NewOperationHistory {
        operation_type: new_history_data["operation_type"].as_str().unwrap().to_string(),
        resource_type: new_history_data["resource_type"].as_str().unwrap().to_string(),
        resource_id: new_history_data["resource_id"].as_str().map(|s| s.to_string()),
        resource_name: new_history_data["resource_name"].as_str().unwrap().to_string(),
        operator: new_history_data["operator"].as_str().unwrap().to_string(),
        details: new_history_data.get("details").map(|v| v.clone()),
    };

    match HistoryService::create(&pool, id, new_history).await {
        Ok(history) => res.render(Json(history)),
        Err(e) => {
            res.status_code(StatusCode::INTERNAL_SERVER_ERROR);
            res.render(Json(serde_json::json!({ "error": e.to_string() })));
        }
    }
}

#[handler]
pub async fn list_history(
    req: &mut Request,
    res: &mut Response,
) {
    let pool = crate::db::get_pool();
    let id = req.param::<String>("id").unwrap();
    let operation_type_filter = req.query("operation_type")
        .map(|s: &str| s.to_string())
        .filter(|s| !s.is_empty());
    let resource_type_filter = req.query("resource_type")
        .map(|s: &str| s.to_string())
        .filter(|s| !s.is_empty());

    tracing::info!("Query params - project_id: {}, operation_type: {:?}, resource_type: {:?}", 
        id, operation_type_filter, resource_type_filter);

    match HistoryService::list(&pool, &id, resource_type_filter, operation_type_filter).await {
        Ok(history) => {
            tracing::info!("Found {} history records", history.len());
            res.render(Json(history))
        },
        Err(e) => {
            res.status_code(StatusCode::INTERNAL_SERVER_ERROR);
            res.render(Json(serde_json::json!({ "error": e.to_string() })));
        }
    }
}

#[handler]
pub async fn delete_history(
    req: &mut Request,
    res: &mut Response,
) {
    let pool = crate::db::get_pool();
    let id = req.param::<String>("id").unwrap();

    match HistoryService::delete(&pool, &id).await {
        Ok(_) => res.render(Json(serde_json::json!({ "message": "History record deleted" }))),
        Err(e) => {
            res.status_code(StatusCode::INTERNAL_SERVER_ERROR);
            res.render(Json(serde_json::json!({ "error": e.to_string() })));
        }
    }
}
