/*! 
  * EC Project Manager - 仪表盘API路由模块
  * 
  * @author 老鬼 <1156346325@qq.com>
  * @官网: https://junjie.laoguicom.top
  * @开源地址: https://gitee.com/Mr_laogui/easy-click-project-management
  * @version 1.0.0
  * @license MIT
  * @copyright (c) 2025 EC Project Manager
  * @description 定义仪表盘相关的API路由
  *  - GET /api/dashboard - 获取仪表盘统计数据
  * 
  * 本项目遵循MIT开源协议，您可以自由使用、修改和分发本代码，但请保留上述版权信息。
  */

use salvo::prelude::*;
use crate::handlers::projects as project_handlers;

pub fn router() -> Router {
    Router::new()
        .push(
            Router::with_path("dashboard")
                .get(project_handlers::get_dashboard_stats)
        )
}
