<template>
  <div class="resources">
    <el-card>
      <template #header>
        <div class="card-header">
          <el-select
            v-model="selectedProjectId"
            placeholder="请选择项目"
            style="width: 250px"
            @change="loadResources"
          >
            <el-option
              v-for="project in projects"
              :key="project.id"
              :label="project.name"
              :value="project.id"
            />
          </el-select>
          <el-select
            v-model="typeFilter"
            placeholder="筛选文件类型"
            clearable
            filterable
            allow-create
            style="width: 150px"
            @change="loadResources"
          >
            <el-option label="png" value="png" />
            <el-option label="jpg" value="jpg" />
            <el-option label="jpeg" value="jpeg" />
            <el-option label="gif" value="gif" />
            <el-option label="bmp" value="bmp" />
            <el-option label="svg" value="svg" />
            <el-option label="webp" value="webp" />
            <el-option label="ico" value="ico" />
            <el-option label="pdf" value="pdf" />
            <el-option label="doc" value="doc" />
            <el-option label="docx" value="docx" />
            <el-option label="xls" value="xls" />
            <el-option label="xlsx" value="xlsx" />
            <el-option label="ppt" value="ppt" />
            <el-option label="pptx" value="pptx" />
            <el-option label="txt" value="txt" />
            <el-option label="rtf" value="rtf" />
            <el-option label="odt" value="odt" />
            <el-option label="ods" value="ods" />
            <el-option label="odp" value="odp" />
            <el-option label="js" value="js" />
            <el-option label="ts" value="ts" />
            <el-option label="java" value="java" />
            <el-option label="py" value="py" />
            <el-option label="cpp" value="cpp" />
            <el-option label="c" value="c" />
            <el-option label="h" value="h" />
            <el-option label="cs" value="cs" />
            <el-option label="php" value="php" />
            <el-option label="rb" value="rb" />
            <el-option label="go" value="go" />
            <el-option label="rs" value="rs" />
            <el-option label="swift" value="swift" />
            <el-option label="kt" value="kt" />
            <el-option label="sql" value="sql" />
            <el-option label="html" value="html" />
            <el-option label="css" value="css" />
            <el-option label="json" value="json" />
            <el-option label="xml" value="xml" />
            <el-option label="yaml" value="yaml" />
            <el-option label="yml" value="yml" />
            <el-option label="zip" value="zip" />
            <el-option label="rar" value="rar" />
            <el-option label="7z" value="7z" />
            <el-option label="tar" value="tar" />
            <el-option label="gz" value="gz" />
            <el-option label="mp3" value="mp3" />
            <el-option label="wav" value="wav" />
            <el-option label="flac" value="flac" />
            <el-option label="aac" value="aac" />
            <el-option label="ogg" value="ogg" />
            <el-option label="mp4" value="mp4" />
            <el-option label="avi" value="avi" />
            <el-option label="mkv" value="mkv" />
            <el-option label="mov" value="mov" />
            <el-option label="wmv" value="wmv" />
            <el-option label="flv" value="flv" />
            <el-option label="webm" value="webm" />
            <el-option label="exe" value="exe" />
            <el-option label="dll" value="dll" />
            <el-option label="so" value="so" />
            <el-option label="apk" value="apk" />
            <el-option label="ipa" value="ipa" />
          </el-select>
          <el-input
            v-model="searchKeyword"
            placeholder="搜索文件名"
            clearable
            style="width: 250px"
            @clear="loadResources"
            @keyup.enter="loadResources"
          >
            <template #prefix>
              <el-icon><Search /></el-icon>
            </template>
          </el-input>
          <el-button type="primary" @click="showUploadDialog">
            <el-icon><Upload /></el-icon>
            上传资源
          </el-button>
        </div>
      </template>

      <el-table :data="resources" v-loading="loading" stripe empty-text="暂无数据">
        <el-table-column prop="id" label="资源ID" width="360" />
        <el-table-column prop="file_name" label="文件名" min-width="200" />
        <el-table-column prop="file_type" label="文件类型" width="100">
          <template #default="{ row }">
            <el-tag>{{ row.file_type }}</el-tag>
          </template>
        </el-table-column>
        <el-table-column prop="file_size" label="文件大小" width="120">
          <template #default="{ row }">
            {{ formatFileSize(row.file_size) }}
          </template>
        </el-table-column>
        <el-table-column prop="uploaded_at" label="上传时间" width="180">
          <template #default="{ row }">
            {{ formatDate(row.uploaded_at) }}
          </template>
        </el-table-column>
        <el-table-column label="操作" width="250" fixed="right">
          <template #default="{ row }">
            <el-button link type="primary" @click="showDownloadDialog(row)">
              <el-icon><Download /></el-icon>
              下载
            </el-button>
            <el-button link type="primary" @click="showEditDialog(row)">
              <el-icon><Edit /></el-icon>
              编辑
            </el-button>
            <el-button link type="danger" @click="handleDelete(row)">
              <el-icon><Delete /></el-icon>
              删除
            </el-button>
          </template>
        </el-table-column>
      </el-table>
    </el-card>

    <el-dialog
      v-model="uploadDialogVisible"
      title="上传资源"
      width="600px"
    >
      <el-upload
        ref="uploadRef"
        :auto-upload="false"
        :on-change="handleFileChange"
        :on-remove="handleFileRemove"
        :file-list="fileList"
        multiple
        drag
      >
        <el-icon class="el-icon--upload"><UploadFilled /></el-icon>
        <div class="el-upload__text">
          将文件拖到此处，或<em>点击上传</em>
        </div>
        <template #tip>
          <div class="el-upload__tip">
            支持多文件上传，不限制文件类型
          </div>
        </template>
      </el-upload>
      <template #footer>
        <el-button @click="uploadDialogVisible = false">取消</el-button>
        <el-button type="primary" @click="handleUpload" :loading="uploading">
          确定
        </el-button>
      </template>
    </el-dialog>

    <el-dialog
      v-model="editDialogVisible"
      title="编辑资源"
      width="500px"
    >
      <el-form :model="editForm" label-width="100px" :rules="editRules" ref="editFormRef">
        <el-form-item label="文件名" prop="file_name">
          <el-input v-model="editForm.file_name" placeholder="请输入新的文件名" />
        </el-form-item>
      </el-form>
      <template #footer>
        <el-button @click="editDialogVisible = false">取消</el-button>
        <el-button type="primary" @click="handleEdit" :loading="editing">
          确定
        </el-button>
      </template>
    </el-dialog>

    <el-dialog
      v-model="downloadDialogVisible"
      :title="`${currentResource?.file_name || '文件'} 下载`"
      width="450px"
      align-center
    >
      <div class="download-dialog-content">
        <div v-if="currentResource?.file_type === 'apk'" class="qrcode-container">
          <div ref="qrCodeRef" class="qrcode"></div>
          <p class="download-tip">扫描二维码下载APK文件</p>
        </div>
        <div class="download-actions">
          <el-button type="primary" size="large" @click="handleDirectDownload">
            <el-icon><Download /></el-icon>
            点击下载
          </el-button>
        </div>
      </div>
      <template #footer>
        <el-button @click="downloadDialogVisible = false">关闭</el-button>
      </template>
    </el-dialog>
  </div>
</template>

<!-- 
  * EC Project Manager - 资源管理页面
  * 
  * @author 老鬼 <1156346325@qq.com>
  * @官网: https://junjie.laoguicom.top
  * @开源地址: https://gitee.com/Mr_laogui/easy-click-project-management
  * @version 1.0.0
  * @license MIT
  * @copyright (c) 2025 EC Project Manager
  * @description 资源管理页面组件
  *  - 资源列表展示
  *  - 资源搜索
  *  - 资源类型筛选
  *  - 上传资源
  *  - 更新资源
  *  - 删除资源
  *  - 下载资源
  *  - APK二维码生成
  * 
  * 本项目遵循MIT开源协议，您可以自由使用、修改和分发本代码，但请保留上述版权信息。
  -->

<script setup lang="ts">
import { ref, onMounted, reactive, nextTick } from 'vue';
import { useRoute } from 'vue-router';
import { ElMessage, ElMessageBox, type FormInstance, type FormRules, type UploadInstance, type UploadUserFile } from 'element-plus';
import { projectApi } from '@/api/project';
import { resourceApi } from '@/api/resource';
import { historyApi } from '@/api/history';
import type { Project, Resource } from '@/types/project';
import type { UpdateResource } from '@/types/resource';
import dayjs from 'dayjs';
import * as QRCode from 'qrcode';

const route = useRoute();
const projects = ref<Project[]>([]);
const resources = ref<Resource[]>([]);
const loading = ref(false);
const selectedProjectId = ref('');
const typeFilter = ref('');
const searchKeyword = ref('');
const uploadDialogVisible = ref(false);
const editDialogVisible = ref(false);
const downloadDialogVisible = ref(false);
const uploading = ref(false);
const editing = ref(false);
const fileList = ref<UploadUserFile[]>([]);
const uploadRef = ref<UploadInstance>();
const editFormRef = ref<FormInstance>();
const qrCodeRef = ref<HTMLDivElement>();
const currentResource = ref<Resource>();

const editForm = reactive<UpdateResource>({
  file_name: '',
});

const editRules: FormRules = {
  file_name: [
    { required: true, message: '请输入文件名', trigger: 'blur' },
    { min: 1, max: 255, message: '长度在 1 到 255 个字符', trigger: 'blur' },
  ],
};

const loadProjects = async () => {
  try {
    projects.value = await projectApi.list();
    if (projects.value.length > 0) {
      const projectId = route.query.projectId as string;
      selectedProjectId.value = projectId || projects.value[0].id;
      if (selectedProjectId.value) {
        loadResources();
      }
    }
  } catch (error) {
    console.error('Failed to load projects:', error);
  }
};

const loadResources = async () => {
  if (!selectedProjectId.value) return;

  loading.value = true;
  try {
    resources.value = await resourceApi.list(
      selectedProjectId.value,
      searchKeyword.value,
      typeFilter.value
    );
  } catch (error) {
    console.error('Failed to load resources:', error);
  } finally {
    loading.value = false;
  }
};

const showUploadDialog = () => {
  if (!selectedProjectId.value) {
    ElMessage.warning('请先选择项目');
    return;
  }
  fileList.value = [];
  uploadDialogVisible.value = true;
};

const handleFileChange = (file: UploadUserFile) => {
  if (file.size > 100 * 1024 * 1024) {
    ElMessage.error('文件大小不能超过 100MB');
    return;
  }
  fileList.value = [file];
};

const handleFileRemove = () => {
  ElMessage.success('文件已移除');
};

const handleUpload = async () => {
  if (fileList.value.length === 0) {
    ElMessage.warning('请先选择文件');
    return;
  }

  uploading.value = true;
  try {
    const files = fileList.value.map(f => f.raw as File);
    const uploadedResources = await resourceApi.upload(selectedProjectId.value, files);
    ElMessage.success(`成功上传 ${uploadedResources.length} 个文件`);
    uploadDialogVisible.value = false;
    loadResources();

    uploadedResources.forEach(resource => {
      historyApi.create(selectedProjectId.value, {
        operation_type: 'upload',
        resource_type: 'resource',
        resource_id: resource.id,
        resource_name: resource.file_name,
        operator: 'admin',
        details: { file_size: resource.file_size },
      });
    });
  } catch (error) {
    console.error('Failed to upload:', error);
  } finally {
    uploading.value = false;
  }
};

const showEditDialog = (resource: Resource) => {
  editForm.file_name = resource.file_name;
  editDialogVisible.value = true;
};

const handleEdit = async () => {
  if (!editFormRef.value) return;

  await editFormRef.value.validate(async (valid) => {
    if (!valid) return;

    editing.value = true;
    try {
      await resourceApi.update(
        selectedProjectId.value,
        resources.value[0].id,
        editForm
      );
      ElMessage.success('更新成功');
      editDialogVisible.value = false;
      loadResources();

      historyApi.create(selectedProjectId.value, {
        operation_type: 'modify',
        resource_type: 'resource',
        resource_id: resources.value[0].id,
        resource_name: editForm.file_name,
        operator: 'admin',
      });
    } catch (error) {
      console.error('Failed to edit:', error);
    } finally {
      editing.value = false;
    }
  });
};

const handleDownload = (resource: Resource) => {
  const url = resourceApi.download(selectedProjectId.value, resource.id);
  window.open(url, '_blank');
};

const handleDelete = async (resource: Resource) => {
  try {
    await ElMessageBox.confirm(
      `确定删除资源 "${resource.file_name}" 吗？`,
      '警告',
      {
        confirmButtonText: '确定',
        cancelButtonText: '取消',
        type: 'warning',
      }
    );
    await resourceApi.delete(selectedProjectId.value, resource.id);
    ElMessage.success('删除成功');
    loadResources();

    historyApi.create(selectedProjectId.value, {
      operation_type: 'delete',
      resource_type: 'resource',
      resource_id: resource.id,
      resource_name: resource.file_name,
      operator: 'admin',
    });
  } catch (error) {
    if (error !== 'cancel') {
      console.error('Failed to delete resource:', error);
    }
  }
};

const showDownloadDialog = (resource: Resource) => {
  currentResource.value = resource;
  downloadDialogVisible.value = true;
  nextTick(() => {
    if (resource.file_type === 'apk' && qrCodeRef.value) {
      const url = resourceApi.download(selectedProjectId.value, resource.id);
      qrCodeRef.value.innerHTML = '';
      QRCode.toCanvas(url, { width: 280, margin: 2 }, (error, canvas) => {
        if (error) {
          console.error('Failed to generate QR code:', error);
          ElMessage.error('生成二维码失败');
          return;
        }
        if (qrCodeRef.value) {
          qrCodeRef.value.appendChild(canvas);
        }
      });
    }
  });
};

const handleDirectDownload = () => {
  if (currentResource.value) {
    const url = resourceApi.download(selectedProjectId.value, currentResource.value.id);
    window.open(url, '_blank');
  }
};

const formatFileSize = (bytes: number) => {
  if (bytes === 0) return '0 B';
  const k = 1024;
  const sizes = ['B', 'KB', 'MB', 'GB'];
  const i = Math.floor(Math.log(bytes) / Math.log(k));
  return Math.round((bytes / Math.pow(k, i)) * 100) / 100 + ' ' + sizes[i];
};

const formatDate = (date: string) => {
  return dayjs(date).format('YYYY-MM-DD HH:mm:ss');
};

onMounted(() => {
  loadProjects();
});
</script>

<style scoped>
.resources {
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

.el-icon--upload {
  font-size: 67px;
  color: #409eff;
}

.el-upload__text {
  font-size: 14px;
  color: #606266;
}

.el-upload__tip {
  font-size: 12px;
  color: #909399;
  margin-top: 10px;
}

.download-dialog-content {
  display: flex;
  flex-direction: column;
  align-items: center;
  gap: 20px;
  padding: 10px 0;
}

.qrcode-container {
  display: flex;
  flex-direction: column;
  align-items: center;
  padding: 10px;
  background-color: #f5f7fa;
  border-radius: 8px;
}

.qrcode {
  display: flex;
  justify-content: center;
  align-items: center;
}

.qrcode canvas {
  border: 1px solid #e4e7ed;
  border-radius: 4px;
  padding: 10px;
  background-color: #fff;
}

.download-tip {
  margin: 10px 0 0 0;
  font-size: 14px;
  color: #606266;
  text-align: center;
}

.download-actions {
  display: flex;
  justify-content: center;
  width: 100%;
}
</style>
