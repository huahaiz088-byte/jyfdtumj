/**
 * API SDK 封装
 * 用于封装项目相关的 API 接口
 * 
 * @author Mr_老鬼
 * @QQ 1156346325
 */

// 全局基础 URL 配置
var API_BASE_URL = "http://192.168.2.4:8080/api";

/**
 * 设置全局基础 URL
 * @param {string} baseUrl - 基础 URL
 */
function setApiBaseUrl(baseUrl) {
    API_BASE_URL = baseUrl;
}

/**
 * 获取当前基础 URL
 * @returns {string} 当前基础 URL
 */
function getApiBaseUrl() {
    return API_BASE_URL;
}

/**
 * 构造函数
 * @param {string} baseUrl - 基础 URL，不传则使用全局配置
 */
function ApiSDK(baseUrl) {
    this.baseUrl = baseUrl || API_BASE_URL;
}

/**
 * 创建 Bug
 * @param {string} projectId - 项目 ID
 * @param {object} data - Bug 数据 {title, description, priority}
 * @param {object} file - 附件文件 {file: "/path/to/file"}
 * @param {number} timeout - 超时时间(毫秒)
 * @returns {object} 请求结果 {success: boolean, data: object, error: string}
 */
ApiSDK.prototype.createBug = function(projectId, data, file, timeout) {
    try {
        if (!projectId || !data) {
            return {
                success: false,
                error: "projectId 和 data 不能为空"
            };
        }
        
        const url = this.baseUrl + "/projects/" + projectId + "/bugs";
        var file = file || {};
        var timeout = timeout || 5 * 1000;
        var response = http.httpPost(url, data, file, timeout, {});
        logd("创建Bug响应: " + JSON.stringify(response));
        
        return {
            success: true,
            data: response
        };
    } catch (e) {
        loge("创建Bug异常: " + e);
        return {
            success: false,
            error: String(e)
        };
    }
};

/**
 * 获取资源下载链接信息
 * @param {string} projectId - 项目 ID
 * @param {string} resourceId - 资源 ID
 * @param {number} timeout - 超时时间(毫秒)
 * @returns {object} 请求结果 {success: boolean, data: object, error: string}
 */
ApiSDK.prototype.getResourceDownloadInfo = function(projectId, resourceId, timeout) {
    try {
        if (!projectId || !resourceId) {
            return {
                success: false,
                error: "projectId 和 resourceId 不能为空"
            };
        }
        
        const url = this.baseUrl + "/projects/" + projectId + "/resources/" + resourceId + "/download";
        var timeout = timeout || 5 * 1000;
        var response = http.httpGet(url, {}, timeout, {});
        logd("获取资源下载信息响应: " + JSON.stringify(response));
        
        return {
            success: true,
            data: response
        };
    } catch (e) {
        loge("获取资源下载信息异常: " + e);
        return {
            success: false,
            error: String(e)
        };
    }
};

/**
 * 下载资源文件
 * @param {string} projectId - 项目 ID
 * @param {string} resourceId - 资源 ID
 * @param {string} savePath - 保存路径
 * @param {number} timeout - 超时时间(毫秒)
 * @returns {object} 下载结果 {success: boolean, data: object, error: string}
 */
ApiSDK.prototype.downloadResource = function(projectId, resourceId, savePath, timeout) {
    try {
        if (!projectId || !resourceId || !savePath) {
            return {
                success: false,
                error: "projectId、resourceId 和 savePath 不能为空"
            };
        }
        
        const url = this.baseUrl + "/projects/" + projectId + "/resources/" + resourceId + "/download";
        var timeout = timeout || 5 * 1000;
        var response = http.downloadFile(url, savePath, timeout, {});
        logd("下载资源文件响应: " + JSON.stringify(response));
        
        return {
            success: true,
            data: response
        };
    } catch (e) {
        loge("下载资源文件异常: " + e);
        return {
            success: false,
            error: String(e)
        };
    }
};
