/*! 
  * EC Project Manager - 热更新API模块
  * 
  * @author 老鬼 <1156346325@qq.com>
  * @官网: https://junjie.laoguicom.top
  * @开源地址: https://gitee.com/Mr_laogui/easy-click-project-management
  * @version 1.0.0
  * @license MIT
  * @copyright (c) 2025 EC Project Manager
  * @description 热更新相关API接口
  *  - 检查上传版本
  *  - 上传热更新
  *  - 获取热更新列表
  *  - 启用版本
  *  - 检查更新
  *  - 下载热更新
  *  - 删除热更新
  * 
  * 本项目遵循MIT开源协议，您可以自由使用、修改和分发本代码，但请保留上述版权信息。
  */

import request from './request';
import type { HotUpdate, UploadCheckResult, UpdateCheckResult } from '@/types/hotUpdate';
import { API_BASE_URL, getDownloadUrl } from '@/config/api';

export const hotUpdateApi = {
  checkUpload: (projectId: string, version: string) => {
    return request.post<UploadCheckResult>(`/projects/${projectId}/uploads/check`, null, {
      params: { version },
    });
  },

  upload: (projectId: string, formData: FormData) => {
    return request.post<HotUpdate>(`/projects/${projectId}/uploads`, formData, {
      headers: {
        'Content-Type': 'multipart/form-data',
      },
    });
  },

  list: (projectId: string, version?: string) => {
    return request.get<HotUpdate[]>(`/projects/${projectId}/updates`, {
      params: { version },
    });
  },

  enable: (projectId: string, versionId: string) => {
    return request.patch<HotUpdate>(`/projects/${projectId}/version`, {
      version_id: versionId,
    });
  },

  check: (projectId: string) => {
    return request.get<UpdateCheckResult>(`/projects/${projectId}/checks`);
  },

  delete: (projectId: string, versionId: string) => {
    return request.delete(`/projects/${projectId}/updates/${versionId}`);
  },

  download: (projectId: string, versionId: string) => {
    return getDownloadUrl(`/projects/${projectId}/updates/${versionId}/download`);
  },
};
