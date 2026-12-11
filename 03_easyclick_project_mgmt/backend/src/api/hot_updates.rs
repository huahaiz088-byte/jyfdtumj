/*! 
  * EC Project Manager - 热更新API路由模块
  * 
  * @author 老鬼 <1156346325@qq.com>
  * @官网: https://junjie.laoguicom.top
  * @开源地址: https://gitee.com/Mr_laogui/easy-click-project-management
  * @version 1.0.0
  * @license MIT
  * @copyright (c) 2025 EC Project Manager
  * @description 定义热更新相关的API路由
  *  - POST /api/projects/{id}/uploads/check - 检查上传版本
  *  - POST /api/projects/{id}/uploads - 上传热更新
  *  - GET /api/projects/{id}/updates - 获取热更新列表
  *  - POST /api/projects/{id}/updates/{version_id}/enable - 启用版本
  *  - GET /api/projects/{id}/checks - 检查更新
  *  - GET /api/projects/{id}/version/{version_id}/download - 下载热更新
  *  - DELETE /api/projects/{id}/updates/{version_id} - 删除热更新
  * 
  * 本项目遵循MIT开源协议，您可以自由使用、修改和分发本代码，但请保留上述版权信息。
  */

use salvo::prelude::*;
use crate::handlers::hot_updates as hot_update_handlers;

pub fn router() -> Router {
    Router::new()
        .push(
            Router::with_path("projects/{id}/uploads/check")
                .post(hot_update_handlers::check_upload)
        )
        .push(
            Router::with_path("projects/{id}/uploads")
                .post(hot_update_handlers::upload_update)
        )
        .push(
            Router::with_path("projects/{id}/updates")
                .get(hot_update_handlers::list_updates)
        )
        .push(
            Router::with_path("projects/{id}/version")
                .patch(hot_update_handlers::enable_version)
        )
        .push(
            Router::with_path("projects/{id}/checks")
                .get(hot_update_handlers::check_update)
        )
        .push(
            Router::with_path("projects/{id}/updates/{version_id}/download")
                .get(hot_update_handlers::download_update)
        )
        .push(
            Router::with_path("projects/{id}/version/{version}/download")
                .get(hot_update_handlers::download_update_by_version)
        )
        .push(
            Router::with_path("projects/{id}/updates/{version_id}")
                .delete(hot_update_handlers::delete_update)
        )
}
