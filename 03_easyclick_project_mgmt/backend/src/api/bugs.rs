/*! 
  * EC Project Manager - Bug跟踪API路由模块
  * 
  * @author 老鬼 <1156346325@qq.com>
  * @官网: https://junjie.laoguicom.top
  * @开源地址: https://gitee.com/Mr_laogui/easy-click-project-management
  * @version 1.0.0
  * @license MIT
  * @copyright (c) 2025 EC Project Manager
  * @description 定义Bug跟踪相关的API路由
  *  - GET /api/projects/{id}/bugs - 获取Bug列表
  *  - POST /api/projects/{id}/bugs - 创建Bug
  *  - PUT /api/projects/{id}/bugs/{bug_id} - 更新Bug
  *  - PUT /api/projects/{id}/bugs/{bug_id}/status - 更新Bug状态
  *  - DELETE /api/projects/{id}/bugs/{bug_id} - 删除Bug
  *  - GET /api/projects/{project_id}/bugs/{bug_id}/download - 下载Bug附件
  * 
  * 本项目遵循MIT开源协议，您可以自由使用、修改和分发本代码，但请保留上述版权信息。
  */

use salvo::prelude::*;
use crate::handlers::bugs as bug_handlers;

pub fn router() -> Router {
    Router::new()
        .push(
            Router::with_path("projects/{id}/bugs")
                .get(bug_handlers::list_bugs)
                .post(bug_handlers::create_bug)
        )
        .push(
            Router::with_path("bugs/{id}")
                .put(bug_handlers::update_bug)
                .delete(bug_handlers::delete_bug)
        )
        .push(
            Router::with_path("bugs/{id}/status")
                .patch(bug_handlers::update_bug_status)
        )
        .push(
            Router::with_path("projects/{project_id}/bugs/{bug_id}/download")
                .get(bug_handlers::download_bug_attachment)
        )
}
