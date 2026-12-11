/*! 
  * EC Project Manager - 资源管理API模块
  * 
  * @author 老鬼 <1156346325@qq.com>
  * @官网: https://junjie.laoguicom.top
  * @开源地址: https://gitee.com/Mr_laogui/easy-click-project-management
  * @version 1.0.0
  * @license MIT
  * @copyright (c) 2025 EC Project Manager
  * @description 资源管理相关API接口
  *  - 获取资源列表
  *  - 获取资源详情
  *  - 上传资源
  *  - 更新资源
  *  - 删除资源
  *  - 下载资源
  * 
  * 本项目遵循MIT开源协议，您可以自由使用、修改和分发本代码，但请保留上述版权信息。
  */

import request from './request';
import type { Resource, UpdateResource } from '@/types/resource';
import { API_BASE_URL, getDownloadUrl } from '@/config/api';

export const resourceApi = {
  list: (projectId: string, name?: string, type?: string) => {
    return request.get<Resource[]>(`/projects/${projectId}/resources`, {
      params: { name, type },
    });
  },

  get: (id: string) => {
    return request.get<Resource>(`/resources/${id}`);
  },

  upload: (projectId: string, files: File[]) => {
    const formData = new FormData();
    files.forEach((file) => {
      formData.append('files', file);
    });
    return request.post<Resource[]>(`/projects/${projectId}/resources`, formData, {
      headers: {
        'Content-Type': 'multipart/form-data',
      },
    });
  },

  update: (projectId: string, resourceId: string, data: UpdateResource) => {
    return request.put<Resource>(`/projects/${projectId}/resources/${resourceId}`, data);
  },

  delete: (projectId: string, resourceId: string) => {
    return request.delete(`/projects/${projectId}/resources/${resourceId}`);
  },

  download: (projectId: string, resourceId: string) => {
    return getDownloadUrl(`/projects/${projectId}/resources/${resourceId}/download`);
  },
};
