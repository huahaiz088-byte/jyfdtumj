/*! 
  * EC Project Manager - 项目类型定义
  * 
  * @author 老鬼 <1156346325@qq.com>
  * @官网: https://junjie.laoguicom.top
  * @开源地址: https://gitee.com/Mr_laogui/easy-click-project-management
  * @version 1.0.0
  * @license MIT
  * @copyright (c) 2025 EC Project Manager
  * @description 项目相关类型定义
  *  - Project: 项目实体
  *  - NewProject: 创建项目请求
  *  - UpdateProject: 更新项目请求
  *  - ProjectStats: 项目统计数据
  *  - DashboardStats: 仪表盘统计数据
  * 
  * 本项目遵循MIT开源协议，您可以自由使用、修改和分发本代码，但请保留上述版权信息。
  */

export interface Project {
  id: string;
  name: string;
  platform: 'android' | 'ios';
  status: '进行' | '暂停' | '维护' | '结束';
  progress: number;
  bugs_count?: number;
  updates_count?: number;
  created_at: string;
}

export interface NewProject {
  name: string;
  platform: 'android' | 'ios';
}

export interface UpdateProject {
  name?: string;
  status?: '进行' | '暂停' | '维护' | '结束';
}

export interface ProjectStats {
  project_id: string;
  total_bugs: number;
  new_bugs: number;
  fixed_bugs: number;
  rejected_bugs: number;
  total_resources: number;
  total_updates: number;
  enabled_updates: number;
}

export interface DashboardStats {
  total_projects: number;
  android_projects: number;
  ios_projects: number;
  total_bugs: number;
  new_bugs: number;
  fixed_bugs: number;
  rejected_bugs: number;
  in_progress_projects: number;
  paused_projects: number;
  maintenance_projects: number;
  completed_projects: number;
  total_updates: number;
  enabled_updates: number;
}
