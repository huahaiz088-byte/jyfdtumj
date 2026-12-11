/*! 
  * EC Project Manager - API配置模块
  * 
  * @author 老鬼 <1156346325@qq.com>
  * @官网: https://junjie.laoguicom.top
  * @开源地址: https://gitee.com/Mr_laogui/easy-click-project-management
  * @version 1.0.0
  * @license MIT
  * @copyright (c) 2025 EC Project Manager
  * @description API配置管理
  *  - 配置API基础URL
  *  - 提供下载URL生成函数
  *  - 支持环境变量配置
  * 
  * 本项目遵循MIT开源协议，您可以自由使用、修改和分发本代码，但请保留上述版权信息。
  */

const API_BASE_URL = import.meta.env.VITE_API_BASE_URL || '/api';

export const getDownloadUrl = (path: string) => {
  if (API_BASE_URL.startsWith('/')) {
    return `${window.location.origin}${API_BASE_URL}${path}`;
  }
  return `${API_BASE_URL}${path}`;
};

export { API_BASE_URL };
