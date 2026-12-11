/*! 
  * EC Project Manager - 项目API模块
  * 
  * @author 老鬼 <1156346325@qq.com>
  * @官网: https://junjie.laoguicom.top
  * @开源地址: https://gitee.com/Mr_laogui/easy-click-project-management
  * @version 1.0.0
  * @license MIT
  * @copyright (c) 2025 EC Project Manager
  * @description 项目相关API接口
  *  - 获取项目列表
  *  - 获取项目详情
  *  - 创建项目
  *  - 更新项目
  *  - 删除项目
  *  - 获取项目统计
  *  - 获取仪表盘统计
  * 
  * 本项目遵循MIT开源协议，您可以自由使用、修改和分发本代码，但请保留上述版权信息。
  */

import request from './request';
import type { Project, NewProject, UpdateProject, ProjectStats, DashboardStats } from '@/types/project';

export const projectApi = {
  list: (name?: string) => {
    return request.get<Project[]>('/projects', { params: { name } });
  },

  get: (id: string) => {
    return request.get<Project>(`/projects/${id}`);
  },

  getStats: (id: string) => {
    return request.get<ProjectStats>(`/projects/${id}/stats`);
  },

  create: (data: NewProject) => {
    return request.post<Project>('/projects', data);
  },

  update: (id: string, data: UpdateProject) => {
    return request.put<Project>(`/projects/${id}`, data);
  },

  delete: (id: string) => {
    return request.delete(`/projects/${id}`);
  },

  getDashboardStats: () => {
    return request.get<DashboardStats>('/dashboard');
  },
};
