/*! 
  * EC Project Manager - 热更新类型定义
  * 
  * @author 老鬼 <1156346325@qq.com>
  * @官网: https://junjie.laoguicom.top
  * @开源地址: https://gitee.com/Mr_laogui/easy-click-project-management
  * @version 1.0.0
  * @license MIT
  * @copyright (c) 2025 EC Project Manager
  * @description 热更新相关类型定义
  *  - HotUpdate: 热更新实体
  *  - UploadCheckResult: 上传检查结果
  *  - UpdateCheckResult: 更新检查结果
  * 
  * 本项目遵循MIT开源协议，您可以自由使用、修改和分发本代码，但请保留上述版权信息。
  */

export interface HotUpdate {
  id: string;
  project_id: string;
  version: string;
  file_path: string;
  is_enabled: boolean;
  dialog: boolean;
  msg: string | null;
  force: boolean;
  md5: string | null;
  download_timeout: number;
  created_at: string;
}

export interface UploadCheckResult {
  action: 'direct_upload' | 'confirm_override' | 'confirm_upgrade' | 'confirm_downgrade';
  message: string;
  current_enabled_version?: string;
  upload_version: string;
  version_compare?: 'higher' | 'lower' | 'equal';
}

export interface UpdateCheckResult {
  download_url: string;
  version: string;
  dialog: boolean;
  msg: string;
  force: boolean;
  md5: string;
  download_timeout: number;
  version_id: string;
  project_id: string;
}
