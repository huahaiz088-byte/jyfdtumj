/*! 
  * EC Project Manager - 资源管理请求处理器模块
  * 
  * @author 老鬼 <1156346325@qq.com>
  * @官网: https://junjie.laoguicom.top
  * @开源地址: https://gitee.com/Mr_laogui/easy-click-project-management
  * @version 1.0.0
  * @license MIT
  * @copyright (c) 2025 EC Project Manager
  * @description 处理资源管理相关的HTTP请求
  *  - 上传资源文件
  *  - 查询资源列表
  *  - 更新资源信息
  *  - 删除资源
  *  - 下载资源文件
  * 
  * 本项目遵循MIT开源协议，您可以自由使用、修改和分发本代码，但请保留上述版权信息。
  */

use salvo::prelude::*;
use crate::models::resource::UpdateResource;
use crate::services::resource::ResourceService;
use std::fs;
use std::path::Path;

#[handler]
pub async fn upload_resources(
    req: &mut Request,
    res: &mut Response,
) {
    let pool = crate::db::get_pool();
    let id = req.param::<String>("id").unwrap();
    let form_data = req.form_data().await.unwrap();

    let mut files_data: Vec<(String, Vec<u8>)> = Vec::new();

    for (_, file) in form_data.files.iter() {
        let file_name = file.name().unwrap().to_string();
        let file_data = std::fs::read(file.path()).unwrap();
        files_data.push((file_name, file_data));
    }

    match ResourceService::upload(&pool, id, files_data).await {
        Ok(resources) => res.render(Json(resources)),
        Err(e) => {
            res.status_code(StatusCode::INTERNAL_SERVER_ERROR);
            res.render(Json(serde_json::json!({ "error": e.to_string() })));
        }
    }
}

#[handler]
pub async fn list_resources(
    req: &mut Request,
    res: &mut Response,
) {
    let pool = crate::db::get_pool();
    let id = req.param::<String>("id").unwrap();
    let search_term = req.query("name")
        .map(|s: &str| s.to_string())
        .filter(|s| !s.is_empty());
    let file_type = req.query("type")
        .map(|s: &str| s.to_string())
        .filter(|s| !s.is_empty());

    match ResourceService::list(&pool, &id, search_term, file_type).await {
        Ok(resources) => res.render(Json(resources)),
        Err(e) => {
            res.status_code(StatusCode::INTERNAL_SERVER_ERROR);
            res.render(Json(serde_json::json!({ "error": e.to_string() })));
        }
    }
}

#[handler]
pub async fn update_resource(
    req: &mut Request,
    res: &mut Response,
) {
    let pool = crate::db::get_pool();
    let resource_id = req.param::<String>("resource_id").unwrap();
    let update_data: serde_json::Value = req.parse_json().await.unwrap();

    let update = UpdateResource {
        file_name: update_data.get("file_name").and_then(|v| v.as_str().map(|s| s.to_string())),
    };

    match ResourceService::update(&pool, &resource_id, update).await {
        Ok(resource) => res.render(Json(resource)),
        Err(e) => {
            res.status_code(StatusCode::INTERNAL_SERVER_ERROR);
            res.render(Json(serde_json::json!({ "error": e.to_string() })));
        }
    }
}

#[handler]
pub async fn delete_resource(
    req: &mut Request,
    res: &mut Response,
) {
    let pool = crate::db::get_pool();
    let resource_id = req.param::<String>("resource_id").unwrap();

    match ResourceService::delete(&pool, &resource_id).await {
        Ok(_) => res.render(Json(serde_json::json!({ "message": "Resource deleted" }))),
        Err(e) => {
            res.status_code(StatusCode::INTERNAL_SERVER_ERROR);
            res.render(Json(serde_json::json!({ "error": e.to_string() })));
        }
    }
}

#[handler]
pub async fn download_resource(
    req: &mut Request,
    res: &mut Response,
) {
    let pool = crate::db::get_pool();
    let _project_id = req.param::<String>("project_id").unwrap();
    let resource_id = req.param::<String>("resource_id").unwrap();

    match ResourceService::get(&pool, &resource_id).await {
        Ok(resource) => {
            let file_data = fs::read(&resource.file_path).unwrap();
            let file_name = Path::new(&resource.file_path).file_name().unwrap().to_str().unwrap();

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
