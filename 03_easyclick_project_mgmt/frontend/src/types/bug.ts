/*! 
  * EC Project Manager - Bug跟踪类型定义
  * 
  * @author 老鬼 <1156346325@qq.com>
  * @官网: https://junjie.laoguicom.top
  * @开源地址: https://gitee.com/Mr_laogui/easy-click-project-management
  * @version 1.0.0
  * @license MIT
  * @copyright (c) 2025 EC Project Manager
  * @description Bug跟踪相关类型定义
  *  - Bug: Bug实体
  *  - NewBug: 创建Bug请求
  *  - UpdateBug: 更新Bug请求
  * 
  * 本项目遵循MIT开源协议，您可以自由使用、修改和分发本代码，但请保留上述版权信息。
  */

export interface Bug {
  id: string;
  project_id: string;
  title: string;
  description: string | null;
  file_path: string | null;
  status: 'New' | 'Fixed' | 'Rejected';
  priority: 'High' | 'Medium' | 'Low';
  created_at: string;
}

export interface NewBug {
  title: string;
  description: string;
  priority: 'High' | 'Medium' | 'Low';
}

export interface UpdateBug {
  title?: string;
  description?: string;
  priority?: 'High' | 'Medium' | 'Low';
}
