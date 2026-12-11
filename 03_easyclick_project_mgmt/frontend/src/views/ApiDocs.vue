<template>
  <div class="api-docs">
    <el-card>
      <template #header>
        <div class="card-header">
          <span class="title">API 使用说明</span>
        </div>
      </template>

      <el-collapse v-model="activeNames">
        <el-collapse-item title="1. 检查热更新接口" name="1">
          <div class="api-section">
            <h3>接口说明</h3>
            <p>客户端调用此接口检查是否有新版本的热更新可用。</p>
            
            <h4>请求信息</h4>
            <el-descriptions :column="1" border>
              <el-descriptions-item label="请求方式">GET</el-descriptions-item>
              <el-descriptions-item label="请求路径">
                <code>/api/projects/{projectId}/checks</code>
              </el-descriptions-item>
              <el-descriptions-item label="路径参数">
                <code>projectId</code> - 项目ID（UUID格式）
              </el-descriptions-item>
              <el-descriptions-item label="查询参数（可选）">
                <code>version</code> - 客户端当前版本号
              </el-descriptions-item>
            </el-descriptions>

            <h4>请求示例</h4>
            <div class="code-block">
              <pre><code>GET /api/projects/550e8400-e29b-41d4-a716-446655440000/checks?version=1.0.0</code></pre>
            </div>

            <h4>响应示例（有更新）</h4>
            <div class="code-block">
              <pre><code>{
  "download_url": "http://localhost:8080/api/projects/550e8400-e29b-41d4-a716-446655440000/updates/660e8400-e29b-41d4-a716-446655440001/download",
  "version": "1.1.0",
  "dialog": true,
  "msg": "🟢 版本升级 1.0.0→1.1.0\n优化部分功能",
  "force": false,
  "md5": "abc123...",
  "download_timeout": 300,
  "version_id": "660e8400-e29b-41d4-a716-446655440001",
  "project_id": "550e8400-e29b-41d4-a716-446655440000"
}</code></pre>
            </div>

            <h4>响应示例（无更新）</h4>
            <div class="code-block">
              <pre><code>{
  "version": "1.0.0",
  "msg": "当前版本(1.0.0)已是最新版本，无需更新"
}</code></pre>
            </div>

            <h4>响应字段说明</h4>
            <el-table :data="hotUpdateFields" stripe border>
              <el-table-column prop="field" label="字段名" width="180" />
              <el-table-column prop="type" label="类型" width="100" />
              <el-table-column prop="description" label="说明" />
            </el-table>
          </div>
        </el-collapse-item>

        <el-collapse-item title="2. 上传Bug接口" name="2">
          <div class="api-section">
            <h3>接口说明</h3>
            <p>用于创建新的Bug记录，支持上传ZIP格式的附件。</p>
            
            <h4>请求信息</h4>
            <el-descriptions :column="1" border>
              <el-descriptions-item label="请求方式">POST</el-descriptions-item>
              <el-descriptions-item label="请求路径">
                <code>/api/projects/{projectId}/bugs</code>
              </el-descriptions-item>
              <el-descriptions-item label="路径参数">
                <code>projectId</code> - 项目ID（UUID格式）
              </el-descriptions-item>
              <el-descriptions-item label="Content-Type">
                <code>multipart/form-data</code>
              </el-descriptions-item>
            </el-descriptions>

            <h4>请求参数</h4>
            <el-table :data="bugUploadParams" stripe border>
              <el-table-column prop="field" label="参数名" width="150" />
              <el-table-column prop="type" label="类型" width="100" />
              <el-table-column prop="required" label="必填" width="80" />
              <el-table-column prop="description" label="说明" />
            </el-table>

            <h4>请求示例（cURL）</h4>
            <div class="code-block">
              <pre><code>curl -X POST http://localhost:8080/api/projects/550e8400-e29b-41d4-a716-446655440000/bugs \
  -F "title=应用崩溃" \
  -F "description=打开应用时闪退" \
  -F "priority=High" \
  -F "file=@bug_report.zip"</code></pre>
            </div>

            <h4>请求示例（JavaScript）</h4>
            <div class="code-block">
              <pre><code>const formData = new FormData();
formData.append('title', '应用崩溃');
formData.append('description', '打开应用时闪退');
formData.append('priority', 'High');
formData.append('file', fileObject);

const response = await fetch('/api/projects/550e8400-e29b-41d4-a716-446655440000/bugs', {
  method: 'POST',
  body: formData
});</code></pre>
            </div>

            <h4>响应示例</h4>
            <div class="code-block">
              <pre><code>{
  "id": "770e8400-e29b-41d4-a716-446655440002",
  "project_id": "550e8400-e29b-41d4-a716-446655440000",
  "title": "应用崩溃",
  "description": "打开应用时闪退",
  "file_path": "projects/550e8400-e29b-41d4-a716-446655440000/bugs/770e8400-e29b-41d4-a716-446655440002.zip",
  "status": "New",
  "priority": "High",
  "created_at": "2024-01-15T10:30:00Z"
}</code></pre>
            </div>

            <h4>注意事项</h4>
            <ul>
              <li>附件文件必须是ZIP格式</li>
              <li>文件大小限制为50MB</li>
              <li>priority可选值：High（高）、Medium（中）、Low（低）</li>
              <li>创建后status默认为"New"（新建）</li>
            </ul>
          </div>
        </el-collapse-item>

        <el-collapse-item title="3. 下载项目资源接口" name="3">
          <div class="api-section">
            <h3>接口说明</h3>
            <p>通过项目ID和资源ID下载指定的资源文件。</p>
            
            <h4>请求信息</h4>
            <el-descriptions :column="1" border>
              <el-descriptions-item label="请求方式">GET</el-descriptions-item>
              <el-descriptions-item label="请求路径">
                <code>/api/projects/{projectId}/resources/{resourceId}/download</code>
              </el-descriptions-item>
              <el-descriptions-item label="路径参数">
                <code>projectId</code> - 项目ID（UUID格式）<br>
                <code>resourceId</code> - 资源ID（UUID格式）
              </el-descriptions-item>
            </el-descriptions>

            <h4>请求示例</h4>
            <div class="code-block">
              <pre><code>GET /api/projects/550e8400-e29b-41d4-a716-446655440000/resources/880e8400-e29b-41d4-a716-446655440000/download</code></pre>
            </div>

            <h4>请求示例（JavaScript）</h4>
            <div class="code-block">
              <pre><code>const projectId = '550e8400-e29b-41d4-a716-446655440000';
const resourceId = '880e8400-e29b-41d4-a716-446655440000';

const downloadUrl = `${window.location.origin}/api/projects/${projectId}/resources/${resourceId}/download`;
window.open(downloadUrl, '_blank');</code></pre>
            </div>

            <h4>响应说明</h4>
            <ul>
              <li>直接返回文件流</li>
              <li>Content-Type: application/octet-stream</li>
              <li>Content-Disposition: attachment; filename="原文件名"</li>
            </ul>

            <h4>完整下载流程示例</h4>
            <div class="code-block">
              <pre><code>// 1. 获取资源列表，找到需要的资源ID
const response = await fetch(`/api/projects/${projectId}/resources`);
const resources = await response.json();

// 2. 找到目标资源
const targetResource = resources.find(r => r.file_name === 'logo.png');
if (!targetResource) {
  console.error('资源不存在');
  return;
}

// 3. 下载资源
const downloadUrl = `${window.location.origin}/api/projects/${projectId}/resources/${targetResource.id}/download`;
window.open(downloadUrl, '_blank');</code></pre>
            </div>

            <h4>注意事项</h4>
            <ul>
              <li>需要同时提供项目ID和资源ID</li>
              <li>资源ID可以在资源管理列表中查看</li>
              <li>支持任意文件类型的下载</li>
              <li>文件名会自动设置为原始文件名</li>
            </ul>
          </div>
        </el-collapse-item>

        <el-collapse-item title="4. 其他常用接口" name="4">
          <div class="api-section">
            <h3>获取项目列表</h3>
            <div class="code-block">
              <pre><code>GET /api/projects?name=关键词（可选）</code></pre>
            </div>

            <h3>获取热更新列表</h3>
            <div class="code-block">
              <pre><code>GET /api/projects/{projectId}/updates?version=关键词（可选）</code></pre>
            </div>

            <h3>获取Bug列表</h3>
            <div class="code-block">
              <pre><code>GET /api/projects/{projectId}/bugs?search=关键词&status=New（可选）</code></pre>
            </div>

            <h3>获取资源列表</h3>
            <div class="code-block">
              <pre><code>GET /api/projects/{projectId}/resources?name=关键词&type=png（可选）</code></pre>
            </div>

            <h3>下载热更新文件</h3>
            <div class="code-block">
              <pre><code>GET /api/projects/{projectId}/updates/{versionId}/download</code></pre>
            </div>

            <h3>下载Bug附件</h3>
            <div class="code-block">
              <pre><code>GET /api/projects/{projectId}/bugs/{bugId}/download</code></pre>
            </div>
          </div>
        </el-collapse-item>
      </el-collapse>
    </el-card>
  </div>
</template>

<!-- 
  * EC Project Manager - API文档页面
  * 
  * @author 老鬼 <1156346325@qq.com>
  * @官网: https://junjie.laoguicom.top
  * @开源地址: https://gitee.com/Mr_laogui/easy-click-project-management
  * @version 1.0.0
  * @license MIT
  * @copyright (c) 2025 EC Project Manager
  * @description API文档页面组件
  *  - 展示项目API文档
  *  - 展示热更新API文档
  *  - 展示Bug跟踪API文档
  *  - 展示资源管理API文档
  *  - 展示操作历史API文档
  * 
  * 本项目遵循MIT开源协议，您可以自由使用、修改和分发本代码，但请保留上述版权信息。
  -->

<script setup lang="ts">
import { ref } from 'vue';

const activeNames = ref(['1']);

const hotUpdateFields = [
  { field: 'download_url', type: 'string', description: '热更新文件的完整下载URL' },
  { field: 'version', type: 'string', description: '服务器端最新版本号' },
  { field: 'dialog', type: 'boolean', description: '是否显示更新对话框' },
  { field: 'msg', type: 'string', description: '更新说明消息' },
  { field: 'force', type: 'boolean', description: '是否强制更新' },
  { field: 'md5', type: 'string', description: '文件MD5校验值' },
  { field: 'download_timeout', type: 'number', description: '下载超时时间（秒）' },
  { field: 'version_id', type: 'string', description: '版本ID（UUID）' },
  { field: 'project_id', type: 'string', description: '项目ID（UUID）' },
];

const bugUploadParams = [
  { field: 'title', type: 'string', required: '是', description: 'Bug标题（2-200字符）' },
  { field: 'description', type: 'string', required: '是', description: 'Bug详细描述' },
  { field: 'priority', type: 'string', required: '是', description: '优先级：High/Medium/Low' },
  { field: 'file', type: 'File', required: '否', description: 'ZIP格式附件（最大50MB）' },
];
</script>

<style scoped>
.api-docs {
  padding: 20px;
}

.card-header {
  display: flex;
  align-items: center;
}

.title {
  font-size: 18px;
  font-weight: bold;
}

.api-section {
  padding: 10px 0;
}

.api-section h3 {
  font-size: 16px;
  margin: 20px 0 10px 0;
  color: #303133;
}

.api-section h4 {
  font-size: 14px;
  margin: 15px 0 8px 0;
  color: #606266;
}

.api-section p {
  color: #606266;
  line-height: 1.6;
}

.api-section ul {
  color: #606266;
  line-height: 1.8;
}

.api-section ul li {
  margin: 5px 0;
}

.code-block {
  background-color: #f5f7fa;
  border: 1px solid #e4e7ed;
  border-radius: 4px;
  padding: 15px;
  margin: 10px 0;
  overflow-x: auto;
}

.code-block pre {
  margin: 0;
  font-family: 'Courier New', Courier, monospace;
  font-size: 13px;
  line-height: 1.5;
  color: #303133;
}

code {
  background-color: #f5f7fa;
  padding: 2px 6px;
  border-radius: 3px;
  font-family: 'Courier New', Courier, monospace;
  font-size: 13px;
  color: #e6a23c;
}

:deep(.el-descriptions__label) {
  font-weight: bold;
}

:deep(.el-collapse-item__header) {
  font-size: 15px;
  font-weight: bold;
}
</style>
