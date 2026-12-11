/*! 
  * EC Project Manager - 操作历史类型定义
  * 
  * @author 老鬼 <1156346325@qq.com>
  * @官网: https://junjie.laoguicom.top
  * @开源地址: https://gitee.com/Mr_laogui/easy-click-project-management
  * @version 1.0.0
  * @license MIT
  * @copyright (c) 2025 EC Project Manager
  * @description 操作历史相关类型定义
  *  - OperationHistory: 操作历史实体
  *  - NewOperationHistory: 创建操作历史请求
  * 
  * 本项目遵循MIT开源协议，您可以自由使用、修改和分发本代码，但请保留上述版权信息。
  */

export interface OperationHistory {
  id: string;
  project_id: string;
  operation_type: 'create' | 'upload' | 'delete' | 'modify' | 'enable' | 'disable';
  resource_type: 'project' | 'update' | 'bug' | 'resource';
  resource_id: string | null;
  resource_name: string;
  operator: string;
  details: Record<string, any> | null;
  created_at: string;
}

export interface NewOperationHistory {
  operation_type: 'create' | 'upload' | 'delete' | 'modify' | 'enable' | 'disable';
  resource_type: 'project' | 'update' | 'bug' | 'resource';
  resource_id?: string;
  resource_name: string;
  operator: string;
  details?: Record<string, any>;
}
