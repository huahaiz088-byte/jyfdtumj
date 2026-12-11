/*! 
  * EC Project Manager - Bug跟踪API模块
  * 
  * @author 老鬼 <1156346325@qq.com>
  * @官网: https://junjie.laoguicom.top
  * @开源地址: https://gitee.com/Mr_laogui/easy-click-project-management
  * @version 1.0.0
  * @license MIT
  * @copyright (c) 2025 EC Project Manager
  * @description Bug跟踪相关API接口
  *  - 获取Bug列表
  *  - 获取Bug详情
  *  - 创建Bug
  *  - 更新Bug
  *  - 更新Bug状态
  *  - 删除Bug
  *  - 下载Bug附件
  * 
  * 本项目遵循MIT开源协议，您可以自由使用、修改和分发本代码，但请保留上述版权信息。
  */

import request from './request';
import type { Bug, NewBug, UpdateBug } from '@/types/bug';
import { API_BASE_URL, getDownloadUrl } from '@/config/api';

export const bugApi = {
  list: (projectId: string, search?: string, status?: string) => {
    return request.get<Bug[]>(`/projects/${projectId}/bugs`, {
      params: { search, status },
    });
  },

  get: (id: string) => {
    return request.get<Bug>(`/bugs/${id}`);
  },

  create: (projectId: string, data: NewBug, file?: File) => {
    const formData = new FormData();
    formData.append('title', data.title);
    formData.append('description', data.description);
    if (file) {
      formData.append('file', file);
    }
    return request.post<Bug>(`/projects/${projectId}/bugs`, formData, {
      headers: {
        'Content-Type': 'multipart/form-data',
      },
    });
  },

  update: (id: string, data: UpdateBug) => {
    return request.put<Bug>(`/bugs/${id}`, data);
  },

  updateStatus: (id: string, status: string) => {
    return request.patch<Bug>(`/bugs/${id}/status`, { status });
  },

  delete: (id: string) => {
    return request.delete(`/bugs/${id}`);
  },

  download: (projectId: string, bugId: string) => {
    return getDownloadUrl(`/projects/${projectId}/bugs/${bugId}/download`);
  },
};
