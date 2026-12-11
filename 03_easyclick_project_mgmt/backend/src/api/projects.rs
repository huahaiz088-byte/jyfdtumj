/*! 
  * EC Project Manager - 项目API路由模块
  * 
  * @author 老鬼 <1156346325@qq.com>
  * @官网: https://junjie.laoguicom.top
  * @开源地址: https://gitee.com/Mr_laogui/easy-click-project-management
  * @version 1.0.0
  * @license MIT
  * @copyright (c) 2025 EC Project Manager
  * @description 定义项目相关的API路由
  *  - GET /api/projects - 获取项目列表
  *  - POST /api/projects - 创建项目
  *  - GET /api/projects/{id} - 获取项目详情
  *  - PUT /api/projects/{id} - 更新项目
  *  - DELETE /api/projects/{id} - 删除项目
  *  - GET /api/projects/{id}/stats - 获取项目统计
  * 
  * 本项目遵循MIT开源协议，您可以自由使用、修改和分发本代码，但请保留上述版权信息。
  */

use salvo::prelude::*;
use crate::handlers::projects as project_handlers;

pub fn router() -> Router {
    Router::new()
        .push(
            Router::with_path("projects")
                .get(project_handlers::list_projects)
                .post(project_handlers::create_project)
                .push(
                    Router::with_path("{id}")
                        .get(project_handlers::get_project)
                        .put(project_handlers::update_project)
                        .delete(project_handlers::delete_project)
                        .push(
                            Router::with_path("stats")
                                .get(project_handlers::get_project_stats)
                        )
                )
        )
}
