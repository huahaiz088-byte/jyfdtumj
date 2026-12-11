/*! 
  * EC Project Manager - 操作历史API模块
  * 
  * @author 老鬼 <1156346325@qq.com>
  * @官网: https://junjie.laoguicom.top
  * @开源地址: https://gitee.com/Mr_laogui/easy-click-project-management
  * @version 1.0.0
  * @license MIT
  * @copyright (c) 2025 EC Project Manager
  * @description 操作历史相关API接口
  *  - 获取操作历史列表
  *  - 创建操作历史记录
  *  - 删除操作历史记录
  * 
  * 本项目遵循MIT开源协议，您可以自由使用、修改和分发本代码，但请保留上述版权信息。
  */

import request from './request';
import type { OperationHistory, NewOperationHistory } from '@/types/history';

export const historyApi = {
  list: (projectId: string, resourceType?: string, operationType?: string) => {
    const params: Record<string, string> = {};
    if (resourceType) params.resource_type = resourceType;
    if (operationType) params.operation_type = operationType;
    return request.get<OperationHistory[]>(`/projects/${projectId}/history`, { params });
  },

  create: (projectId: string, data: NewOperationHistory) => {
    return request.post<OperationHistory>(`/projects/${projectId}/history`, data);
  },

  delete: (id: string) => {
    return request.delete(`/history/${id}`);
  },
};
