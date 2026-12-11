/*! 
  * EC Project Manager - 资源管理API路由模块
  * 
  * @author 老鬼 <1156346325@qq.com>
  * @官网: https://junjie.laoguicom.top
  * @开源地址: https://gitee.com/Mr_laogui/easy-click-project-management
  * @version 1.0.0
  * @license MIT
  * @copyright (c) 2025 EC Project Manager
  * @description 定义资源管理相关的API路由
  *  - GET /api/projects/{id}/resources - 获取资源列表
  *  - POST /api/projects/{id}/resources - 上传资源
  *  - PUT /api/projects/{id}/resources/{resource_id} - 更新资源
  *  - DELETE /api/projects/{id}/resources/{resource_id} - 删除资源
  *  - GET /api/projects/{id}/resources/{resource_id}/download - 下载资源
  * 
  * 本项目遵循MIT开源协议，您可以自由使用、修改和分发本代码，但请保留上述版权信息。
  */

use salvo::prelude::*;
use crate::handlers::resources as resource_handlers;

pub fn router() -> Router {
    Router::new()
        .push(
            Router::with_path("projects/{id}/resources")
                .get(resource_handlers::list_resources)
                .post(resource_handlers::upload_resources)
        )
        .push(
            Router::with_path("projects/{id}/resources/{resource_id}")
                .put(resource_handlers::update_resource)
                .delete(resource_handlers::delete_resource)
        )
        .push(
            Router::with_path("projects/{project_id}/resources/{resource_id}/download")
                .get(resource_handlers::download_resource)
        )
}
