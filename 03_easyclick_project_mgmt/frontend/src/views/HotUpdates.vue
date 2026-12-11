<template>
  <div class="hot-updates">
    <el-card>
      <template #header>
        <div class="card-header">
          <el-select
            v-model="selectedProjectId"
            placeholder="请选择项目"
            style="width: 300px"
            @change="loadUpdates"
          >
            <el-option
              v-for="project in projects"
              :key="project.id"
              :label="project.name"
              :value="project.id"
            />
          </el-select>
          <el-input
            v-model="searchKeyword"
            placeholder="搜索版本号"
            clearable
            style="width: 200px"
            @clear="loadUpdates"
            @keyup.enter="loadUpdates"
          >
            <template #prefix>
              <el-icon><Search /></el-icon>
            </template>
          </el-input>
          <el-button type="primary" @click="showUploadDialog">
            <el-icon><Upload /></el-icon>
            上传新版本
          </el-button>
        </div>
      </template>

      <el-table :data="updates" v-loading="loading" stripe empty-text="暂无数据">
        <el-table-column prop="version" label="版本号" width="150" />
        <el-table-column prop="is_enabled" label="启用状态" width="100">
          <template #default="{ row }">
            <el-tag :type="row.is_enabled ? 'success' : 'info'">
              {{ row.is_enabled ? '已启用' : '已禁用' }}
            </el-tag>
          </template>
        </el-table-column>
        <el-table-column prop="dialog" label="对话框提示" width="100">
          <template #default="{ row }">
            <el-tag :type="row.dialog ? 'primary' : 'info'">
              {{ row.dialog ? '是' : '否' }}
            </el-tag>
          </template>
        </el-table-column>
        <el-table-column prop="force" label="强制更新" width="100">
          <template #default="{ row }">
            <el-tag :type="row.force ? 'danger' : 'info'">
              {{ row.force ? '是' : '否' }}
            </el-tag>
          </template>
        </el-table-column>
        <el-table-column prop="download_timeout" label="下载超时(秒)" width="120" />
        <el-table-column prop="msg" label="更新说明" min-width="200" show-overflow-tooltip />
        <el-table-column prop="md5" label="MD5" width="200" show-overflow-tooltip />
        <el-table-column prop="created_at" label="创建时间" width="180">
          <template #default="{ row }">
            {{ formatDate(row.created_at) }}
          </template>
        </el-table-column>
        <el-table-column label="操作" width="250" fixed="right">
          <template #default="{ row }">
            <el-button
              v-if="!row.is_enabled"
              link
              type="success"
              @click="handleEnable(row)"
            >
              <el-icon><CircleCheck /></el-icon>
              启用
            </el-button>
            <el-button link type="primary" @click="handleDownload(row)">
              <el-icon><Download /></el-icon>
              下载
            </el-button>
            <el-button link type="danger" @click="handleDelete(row)">
              <el-icon><Delete /></el-icon>
              删除
            </el-button>
          </template>
        </el-table-column>
      </el-table>
    </el-card>

    <el-dialog v-model="uploadDialogVisible" title="上传热更新版本" width="600px">
      <el-form :model="uploadForm" label-width="120px" :rules="uploadRules" ref="uploadFormRef">
        <el-form-item label="选择文件" prop="file" required>
          <el-upload
            ref="uploadRef"
            :auto-upload="false"
            :on-change="handleFileChange"
            :show-file-list="false"
            accept=".iec"
          >
            <el-button type="primary">
              <el-icon><Upload /></el-icon>
              选择 .iec 文件
            </el-button>
            <template #tip>
              <div class="el-upload__tip">
                只能上传 .iec 格式的文件
              </div>
            </template>
          </el-upload>
          <div v-if="uploadForm.file" class="file-info">
            <el-icon><Document /></el-icon>
            <span>{{ uploadForm.file.name }}</span>
          </div>
        </el-form-item>
        <el-form-item label="版本号" prop="version">
          <el-input v-model="uploadForm.version" placeholder="自动从文件读取，支持纯数字或语义化版本号（如：100、1.0.0）" />
        </el-form-item>
        <el-form-item label="MD5值">
          <el-input v-model="uploadForm.md5" placeholder="自动从文件计算" readonly />
        </el-form-item>
        <el-form-item label="显示对话框" prop="dialog">
          <el-switch v-model="uploadForm.dialog" />
        </el-form-item>
        <el-form-item label="强制更新" prop="force">
          <el-switch v-model="uploadForm.force" />
        </el-form-item>
        <el-form-item label="下载超时(秒)" prop="download_timeout">
          <el-input-number v-model="uploadForm.download_timeout" :min="10" :max="600" />
        </el-form-item>
        <el-form-item label="更新说明" prop="msg">
          <el-input
            v-model="uploadForm.msg"
            type="textarea"
            :rows="3"
            placeholder="请输入更新说明"
          />
        </el-form-item>
      </el-form>
      <template #footer>
        <el-button @click="uploadDialogVisible = false">取消</el-button>
        <el-button type="primary" @click="handleCheckUpload" :loading="checking">
          检查并上传
        </el-button>
      </template>
    </el-dialog>

    <el-dialog v-model="confirmDialogVisible" :title="confirmTitle" width="500px">
      <el-alert :title="confirmMessage" type="warning" :closable="false" show-icon />
      <template #footer>
        <el-button @click="confirmDialogVisible = false">取消</el-button>
        <el-button type="primary" @click="handleConfirmUpload" :loading="uploading">
          确认上传
        </el-button>
      </template>
    </el-dialog>
  </div>
</template>

<!-- 
  * EC Project Manager - 热更新管理页面
  * 
  * @author 老鬼 <1156346325@qq.com>
  * @官网: https://junjie.laoguicom.top
  * @开源地址: https://gitee.com/Mr_laogui/easy-click-project-management
  * @version 1.0.0
  * @license MIT
  * @copyright (c) 2025 EC Project Manager
  * @description 热更新管理页面组件
  *  - 热更新列表展示
  *  - 上传热更新
  *  - 启用/禁用版本
  *  - 删除版本
  *  - 版本检查
  * 
  * 本项目遵循MIT开源协议，您可以自由使用、修改和分发本代码，但请保留上述版权信息。
  -->

<script setup lang="ts">
import { ref, onMounted, reactive } from 'vue';
import { useRoute } from 'vue-router';
import { ElMessage, ElMessageBox, type FormInstance, type FormRules, type UploadInstance } from 'element-plus';
import { projectApi } from '@/api/project';
import { hotUpdateApi } from '@/api/hotUpdate';
import { historyApi } from '@/api/history';
import type { Project } from '@/types/project';
import type { HotUpdate, UploadCheckResult } from '@/types/hotUpdate';
import dayjs from 'dayjs';
import CryptoJS from 'crypto-js';

const route = useRoute();
const projects = ref<Project[]>([]);
const updates = ref<HotUpdate[]>([]);
const loading = ref(false);
const selectedProjectId = ref('');
const searchKeyword = ref('');
const uploadDialogVisible = ref(false);
const confirmDialogVisible = ref(false);
const checking = ref(false);
const uploading = ref(false);
const confirmTitle = ref('');
const confirmMessage = ref('');

const uploadRef = ref<UploadInstance>();
const uploadFormRef = ref<FormInstance>();

const uploadForm = reactive({
  file: null as File | null,
  version: '',
  md5: '',
  dialog: true,
  force: false,
  download_timeout: 300,
  msg: '',
});

const uploadRules: FormRules = {
  version: [
    { required: true, message: '请输入版本号', trigger: 'blur' },
    { 
      pattern: /^\d+(\.\d+){0,2}$/,
      message: '版本号格式不正确，支持纯数字或三段式版本号（如：100、1.0.0）',
      trigger: 'blur'
    }
  ],
  dialog: [{ required: true, message: '请选择是否显示对话框', trigger: 'change' }],
  download_timeout: [
    { required: true, message: '请输入下载超时时间', trigger: 'blur' },
    { type: 'number', min: 10, max: 600, message: '超时时间在 10-600 秒之间', trigger: 'blur' },
  ],
};

const loadProjects = async () => {
  try {
    projects.value = await projectApi.list();
    if (projects.value.length > 0) {
      const projectId = route.query.projectId as string;
      selectedProjectId.value = projectId || projects.value[0].id;
      if (selectedProjectId.value) {
        loadUpdates();
      }
    }
  } catch (error) {
    console.error('Failed to load projects:', error);
  }
};

const loadUpdates = async () => {
  if (!selectedProjectId.value) return;

  loading.value = true;
  try {
    updates.value = await hotUpdateApi.list(selectedProjectId.value, searchKeyword.value);
  } catch (error) {
    console.error('Failed to load updates:', error);
  } finally {
    loading.value = false;
  }
};

const showUploadDialog = () => {
  if (!selectedProjectId.value) {
    ElMessage.warning('请先选择项目');
    return;
  }
  uploadForm.file = null;
  uploadForm.version = '';
  uploadForm.dialog = true;
  uploadForm.force = false;
  uploadForm.download_timeout = 300;
  uploadForm.msg = '';
  uploadDialogVisible.value = true;
};

const handleFileChange = async (file: any) => {
  uploadForm.file = file.raw;
  
  try {
    const arrayBuffer = await file.raw.arrayBuffer();
    const uint8Array = new Uint8Array(arrayBuffer);
    
    const textDecoder = new TextDecoder('utf-8');
    const content = textDecoder.decode(uint8Array);
    
    const versionMatch = content.match(/version["']?\s*[:=]\s*["']?(\d+(?:\.\d+)*)/i);
    if (versionMatch && versionMatch[1]) {
      uploadForm.version = versionMatch[1];
    }
    
    const wordArray = CryptoJS.lib.WordArray.create(uint8Array);
    const md5Hash = CryptoJS.MD5(wordArray).toString();
    uploadForm.md5 = md5Hash;
    
    ElMessage.success(`文件已选择，版本号: ${uploadForm.version}`);
  } catch (error) {
    console.error('Failed to read file:', error);
    ElMessage.warning('文件读取失败，请手动输入版本号');
  }
};

const handleCheckUpload = async () => {
  if (!uploadForm.file) {
    ElMessage.warning('请先选择文件');
    return;
  }

  checking.value = true;
  try {
    const result = await hotUpdateApi.checkUpload(selectedProjectId.value, uploadForm.version);
    
    if (result.action === 'direct_upload') {
      handleConfirmUpload();
    } else {
      confirmTitle.value = result.action === 'confirm_override' 
        ? '版本已存在' 
        : result.action === 'confirm_upgrade' 
        ? '版本升级' 
        : '版本降级';
      confirmMessage.value = result.message;
      confirmDialogVisible.value = true;
    }
  } catch (error) {
    console.error('Failed to check upload:', error);
  } finally {
    checking.value = false;
  }
};

const handleConfirmUpload = async () => {
  if (!uploadForm.file || !uploadFormRef.value) return;

  uploading.value = true;
  try {
    const formData = new FormData();
    formData.append('file', uploadForm.file);
    formData.append('version', uploadForm.version);
    formData.append('md5', uploadForm.md5);
    formData.append('dialog', uploadForm.dialog.toString());
    formData.append('force', uploadForm.force.toString());
    formData.append('download_timeout', uploadForm.download_timeout.toString());
    if (uploadForm.msg) {
      formData.append('msg', uploadForm.msg);
    }
    formData.append('confirmed', 'true');

    const update = await hotUpdateApi.upload(selectedProjectId.value, formData);
    
    ElMessage.success('上传成功');
    uploadDialogVisible.value = false;
    confirmDialogVisible.value = false;
    loadUpdates();

    await historyApi.create(selectedProjectId.value, {
      operation_type: 'upload',
      resource_type: 'update',
      resource_id: update.id,
      resource_name: update.version,
      operator: 'admin',
      details: {
        dialog: uploadForm.dialog,
        force: uploadForm.force,
        download_timeout: uploadForm.download_timeout,
      },
    });
  } catch (error) {
    console.error('Failed to upload:', error);
  } finally {
    uploading.value = false;
  }
};

const handleEnable = async (update: HotUpdate) => {
  try {
    await hotUpdateApi.enable(selectedProjectId.value, update.id);
    ElMessage.success('启用成功');
    loadUpdates();

    await historyApi.create(selectedProjectId.value, {
      operation_type: 'enable',
      resource_type: 'update',
      resource_id: update.id,
      resource_name: update.version,
      operator: 'admin',
    });
  } catch (error) {
    console.error('Failed to enable update:', error);
  }
};

const handleDownload = (update: HotUpdate) => {
  const url = hotUpdateApi.download(selectedProjectId.value, update.id);
  window.open(url, '_blank');
};

const handleDelete = async (update: HotUpdate) => {
  if (update.is_enabled) {
    ElMessage.warning('无法删除已启用的版本');
    return;
  }

  try {
    await ElMessageBox.confirm(
      `确定删除版本 "${update.version}" 吗？`,
      '警告',
      {
        confirmButtonText: '确定',
        cancelButtonText: '取消',
        type: 'warning',
      }
    );
    await hotUpdateApi.delete(selectedProjectId.value, update.id);
    ElMessage.success('删除成功');
    loadUpdates();

    await historyApi.create(selectedProjectId.value, {
      operation_type: 'delete',
      resource_type: 'update',
      resource_id: update.id,
      resource_name: update.version,
      operator: 'admin',
    });
  } catch (error) {
    if (error !== 'cancel') {
      console.error('Failed to delete update:', error);
    }
  }
};

const formatDate = (date: string) => {
  return dayjs(date).format('YYYY-MM-DD HH:mm:ss');
};

onMounted(() => {
  loadProjects();
});
</script>

<style scoped>
.hot-updates {
  padding: 20px;
}

.card-header {
  display: flex;
  gap: 10px;
  align-items: center;
}

.el-table {
  margin-top: 20px;
}

.file-info {
  display: flex;
  align-items: center;
  gap: 10px;
  padding: 10px;
  background-color: #f5f7fa;
  border-radius: 4px;
  margin-top: 10px;
}

.el-upload__tip {
  font-size: 12px;
  color: #909399;
  margin-top: 5px;
}
</style>
