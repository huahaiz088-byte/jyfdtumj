/*! 
  * EC Project Manager - HTTP请求模块
  * 
  * @author 老鬼 <1156346325@qq.com>
  * @官网: https://junjie.laoguicom.top
  * @开源地址: https://gitee.com/Mr_laogui/easy-click-project-management
  * @version 1.0.0
  * @license MIT
  * @copyright (c) 2025 EC Project Manager
  * @description 封装axios HTTP请求
  *  - 配置请求基础URL
  *  - 配置请求超时
  *  - 配置响应拦截器
  *  - 统一错误处理
  * 
  * 本项目遵循MIT开源协议，您可以自由使用、修改和分发本代码，但请保留上述版权信息。
  */

import axios, { AxiosInstance, AxiosRequestConfig } from 'axios';
import { ElMessage } from 'element-plus';

const axiosInstance = axios.create({
  baseURL: '/api',
  timeout: 30000,
});

axiosInstance.interceptors.response.use(
  (response) => {
    return response.data;
  },
  (error) => {
    ElMessage.error(error.response?.data?.error || error.message || '请求失败');
    return Promise.reject(error);
  }
);

type RequestInstance = {
  get<T = any>(url: string, config?: AxiosRequestConfig): Promise<T>;
  post<T = any>(url: string, data?: any, config?: AxiosRequestConfig): Promise<T>;
  put<T = any>(url: string, data?: any, config?: AxiosRequestConfig): Promise<T>;
  delete<T = any>(url: string, config?: AxiosRequestConfig): Promise<T>;
  patch<T = any>(url: string, data?: any, config?: AxiosRequestConfig): Promise<T>;
};

const request: RequestInstance = {
  get: (url, config) => axiosInstance.get(url, config) as any,
  post: (url, data, config) => axiosInstance.post(url, data, config) as any,
  put: (url, data, config) => axiosInstance.put(url, data, config) as any,
  delete: (url, config) => axiosInstance.delete(url, config) as any,
  patch: (url, data, config) => axiosInstance.patch(url, data, config) as any,
};

export default request;
