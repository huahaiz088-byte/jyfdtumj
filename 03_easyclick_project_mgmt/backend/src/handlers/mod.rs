/*! 
  * EC Project Manager - 请求处理器模块
  * 
  * @author 老鬼 <1156346325@qq.com>
  * @官网: https://junjie.laoguicom.top
  * @开源地址: https://gitee.com/Mr_laogui/easy-click-project-management
  * @version 1.0.0
  * @license MIT
  * @copyright (c) 2025 EC Project Manager
  * @description 提供所有HTTP请求处理器
  *  - 项目请求处理器
  *  - 热更新请求处理器
  *  - Bug跟踪请求处理器
  *  - 资源管理请求处理器
  *  - 操作历史请求处理器
  * 
  * 本项目遵循MIT开源协议，您可以自由使用、修改和分发本代码，但请保留上述版权信息。
  */

pub mod projects;
pub mod hot_updates;
pub mod bugs;
pub mod resources;
pub mod history;
