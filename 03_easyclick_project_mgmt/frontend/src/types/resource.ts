/*! 
  * EC Project Manager - 资源管理类型定义
  * 
  * @author 老鬼 <1156346325@qq.com>
  * @官网: https://junjie.laoguicom.top
  * @开源地址: https://gitee.com/Mr_laogui/easy-click-project-management
  * @version 1.0.0
  * @license MIT
  * @copyright (c) 2025 EC Project Manager
  * @description 资源管理相关类型定义
  *  - Resource: 资源实体
  *  - UpdateResource: 更新资源请求
  * 
  * 本项目遵循MIT开源协议，您可以自由使用、修改和分发本代码，但请保留上述版权信息。
  */

export interface Resource {
  id: string;
  project_id: string;
  file_name: string;
  file_type: string;
  file_path: string;
  file_size: number;
  uploaded_at: string;
}

export interface UpdateResource {
  file_name: string;
}
