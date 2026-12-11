// 引入 apiSDK
//将apiSDK.js放在js目录下
//
// @author Mr_老鬼
// @QQ 1156346325

// ==================== 基础使用示例 ====================

// 1. 使用默认基础 URL 创建实例
let api = new ApiSDK();

// 2. 设置全局基础 URL
setApiBaseUrl("http://192.168.2.4:8080/api");

// 3. 使用自定义基础 URL 创建实例
let customApi = new ApiSDK("http://custom-server.com/api");

// ==================== 创建 Bug 示例 ====================

function exampleCreateBug() {
    let projectId = "cf468cb3-ea00-4a37-a3fb-29f4696ce3c1";
    let result = api.createBug(projectId, {
        "title": "测试bug",
        "description": "测试bug描述",
        "priority": "High"
    }, {"file": "/sdcard/1769332329355.zip"});

    if (result.success) {
        logd("创建Bug成功: " + JSON.stringify(result.data));
    } else {
        loge("创建Bug失败: " + result.error);
    }
}

// ==================== 获取资源下载信息示例 ====================

function exampleGetResourceInfo() {
    let projectId = "cf468cb3-ea00-4a37-a3fb-29f4696ce3c1";
    let resourceId = "8ff30ca4-fb86-449a-a259-5da7703db249";
    let result = api.getResourceDownloadInfo(projectId, resourceId);

    if (result.success) {
        logd("获取资源信息成功: " + JSON.stringify(result.data));
    } else {
        loge("获取资源信息失败: " + result.error);
    }
}

// ==================== 下载资源文件示例 ====================

function exampleDownloadResource() {
    let projectId = "cf468cb3-ea00-4a37-a3fb-29f4696ce3c1";
    let resourceId = "8ff30ca4-fb86-449a-a259-5da7703db249";
    let savePath = "/sdcard/aaa.js";
    let result = api.downloadResource(projectId, resourceId, savePath);

    if (result.success) {
        logd("下载资源成功，已保存到: " + savePath);
    } else {
        loge("下载资源失败: " + result.error);
    }
}

// ==================== 完整流程示例 ====================

function exampleCompleteFlow() {
    // 1. 创建 Bug
    logd("=== 开始创建Bug ===");
    let bugResult = api.createBug(
        "cf468cb3-ea00-4a37-a3fb-29f4696ce3c1",
        {
            "title": "性能优化bug",
            "description": "页面加载速度过慢",
            "priority": "High"
        },
        {}
    );

    if (bugResult.success) {
        logd("Bug创建成功");
    } else {
        loge("Bug创建失败: " + bugResult.error);
        return;
    }

    // 2. 获取资源信息
    logd("\n=== 获取资源信息 ===");
    let infoResult = api.getResourceDownloadInfo(
        "cf468cb3-ea00-4a37-a3fb-29f4696ce3c1",
        "8ff30ca4-fb86-449a-a259-5da7703db249"
    );

    if (infoResult.success) {
        logd("资源信息获取成功");
    } else {
        loge("资源信息获取失败: " + infoResult.error);
        return;
    }

    // 3. 下载资源
    logd("\n=== 开始下载资源 ===");
    let downloadResult = api.downloadResource(
        "cf468cb3-ea00-4a37-a3fb-29f4696ce3c1",
        "8ff30ca4-fb86-449a-a259-5da7703db249",
        "/sdcard/downloaded_file.js"
    );

    if (downloadResult.success) {
        logd("资源下载成功");
    } else {
        loge("资源下载失败: " + downloadResult.error);
    }
}

// ==================== 错误处理示例 ====================

function exampleErrorHandling() {
    // 1. 缺少必填参数
    logd("=== 测试缺少参数 ===");
    let result1 = api.createBug("", {"title": "test"});
    if (!result1.success) {
        logd("预期错误: " + result1.error);
    }

    // 2. 空项目ID
    let result2 = api.getResourceDownloadInfo(null, "resource-id");
    if (!result2.success) {
        logd("预期错误: " + result2.error);
    }

    // 3. 缺少保存路径
    let result3 = api.downloadResource("project-id", "resource-id", "");
    if (!result3.success) {
        logd("预期错误: " + result3.error);
    }
}

// ==================== 多实例示例 ====================

function exampleMultipleInstances() {
    // 开发环境实例
    let devApi = new ApiSDK("http://dev-server.com/api");

    // 生产环境实例
    let prodApi = new ApiSDK("http://prod-server.com/api");

    logd("开发环境API: " + devApi.baseUrl);
    logd("生产环境API: " + prodApi.baseUrl);
    logd("当前全局API: " + getApiBaseUrl());
}

// ==================== 执行示例 ====================

// 运行示例
// exampleCreateBug();
// exampleGetResourceInfo();
// exampleDownloadResource();
// exampleCompleteFlow();
// exampleErrorHandling();
// exampleMultipleInstances();

