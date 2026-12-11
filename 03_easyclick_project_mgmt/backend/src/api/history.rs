/*! 
  * EC Project Manager - 操作历史API路由模块
  * 
  * @author 老鬼 <1156346325@qq.com>
  * @官网: https://junjie.laoguicom.top
  * @开源地址: https://gitee.com/Mr_laogui/easy-click-project-management
  * @version 1.0.0
  * @license MIT
  * @copyright (c) 2025 EC Project Manager
  * @description 定义操作历史相关的API路由
  *  - GET /api/projects/{id}/history - 获取操作历史列表
  *  - POST /api/projects/{id}/history - 创建操作历史记录
  *  - DELETE /api/projects/{id}/history/{history_id} - 删除操作历史记录
  * 
  * 本项目遵循MIT开源协议，您可以自由使用、修改和分发本代码，但请保留上述版权信息。
  */

use salvo::prelude::*;
use crate::handlers::history as history_handlers;

pub fn router() -> Router {
    Router::new()
        .push(
            Router::with_path("projects/{id}/history")
                .get(history_handlers::list_history)
                .post(history_handlers::create_history)
        )
        .push(
            Router::with_path("history/{id}")
                .delete(history_handlers::delete_history)
        )
}
