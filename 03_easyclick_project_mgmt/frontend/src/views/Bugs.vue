<template>
  <div class="bugs">
    <el-card>
      <template #header>
        <div class="card-header">
          <el-select
            v-model="selectedProjectId"
            placeholder="请选择项目"
            style="width: 250px"
            @change="loadBugs"
          >
            <el-option
              v-for="project in projects"
              :key="project.id"
              :label="project.name"
              :value="project.id"
            />
          </el-select>
          <el-select
            v-model="statusFilter"
            placeholder="筛选状态"
            clearable
            style="width: 150px"
            @change="loadBugs"
          >
            <el-option label="新建" value="New" />
            <el-option label="已修复" value="Fixed" />
            <el-option label="已拒绝" value="Rejected" />
          </el-select>
          <el-input
            v-model="searchKeyword"
            placeholder="搜索标题或描述"
            clearable
            style="width: 250px"
            @clear="loadBugs"
            @keyup.enter="loadBugs"
          >
            <template #prefix>
              <el-icon><Search /></el-icon>
            </template>
          </el-input>
          <el-button type="primary" @click="showCreateDialog">
            <el-icon><Plus /></el-icon>
            创建Bug
          </el-button>
        </div>
      </template>

      <el-table :data="bugs" v-loading="loading" stripe empty-text="暂无数据">
        <el-table-column prop="title" label="标题" min-width="200" />
        <el-table-column prop="description" label="描述" min-width="200" show-overflow-tooltip />
        <el-table-column prop="status" label="状态" width="100">
          <template #default="{ row }">
            <el-tag :type="getStatusType(row.status)">
              {{ getStatusText(row.status) }}
            </el-tag>
          </template>
        </el-table-column>
        <el-table-column prop="priority" label="优先级" width="100">
          <template #default="{ row }">
            <el-tag :type="getPriorityType(row.priority)">
              {{ getPriorityText(row.priority) }}
            </el-tag>
          </template>
        </el-table-column>
        <el-table-column prop="file_path" label="附件" width="100">
          <template #default="{ row }">
            <el-button
              v-if="row.file_path"
              link
              type="primary"
              @click="handleDownload(row)"
            >
              <el-icon><Download /></el-icon>
              下载
            </el-button>
            <span v-else style="color: #909399">无</span>
          </template>
        </el-table-column>
        <el-table-column prop="created_at" label="创建时间" width="180">
          <template #default="{ row }">
            {{ formatDate(row.created_at) }}
          </template>
        </el-table-column>
        <el-table-column label="操作" width="280" fixed="right">
          <template #default="{ row }">
            <div class="action-buttons">
              <el-button link type="primary" @click="showEditDialog(row)">
                <el-icon><Edit /></el-icon>
                编辑
              </el-button>
              <el-dropdown @command="(cmd) => handleStatusChange(row, cmd)">
                <el-button link type="warning">
                  <el-icon><RefreshRight /></el-icon>
                  状态
                  <el-icon class="el-icon--right"><ArrowDown /></el-icon>
                </el-button>
                <template #dropdown>
                  <el-dropdown-menu>
                    <el-dropdown-item command="New" :disabled="row.status === 'New'">
                      新建
                    </el-dropdown-item>
                    <el-dropdown-item command="Fixed" :disabled="row.status === 'Fixed'">
                      已修复
                    </el-dropdown-item>
                    <el-dropdown-item command="Rejected" :disabled="row.status === 'Rejected'">
                      已拒绝
                    </el-dropdown-item>
                  </el-dropdown-menu>
                </template>
              </el-dropdown>
              <el-button link type="danger" @click="handleDelete(row)">
                <el-icon><Delete /></el-icon>
                删除
              </el-button>
            </div>
          </template>
        </el-table-column>
      </el-table>
    </el-card>

    <el-dialog
      v-model="dialogVisible"
      :title="isEdit ? '编辑Bug' : '创建Bug'"
      width="600px"
    >
      <el-form :model="form" label-width="100px" :rules="rules" ref="formRef">
        <el-form-item label="标题" prop="title">
          <el-input v-model="form.title" placeholder="请输入Bug标题" />
        </el-form-item>
        <el-form-item label="描述" prop="description">
          <el-input
            v-model="form.description"
            type="textarea"
            :rows="4"
            placeholder="请输入Bug描述"
          />
        </el-form-item>
        <el-form-item label="优先级" prop="priority">
          <el-select v-model="form.priority" placeholder="请选择优先级">
            <el-option label="高" value="High" />
            <el-option label="中" value="Medium" />
            <el-option label="低" value="Low" />
          </el-select>
        </el-form-item>
        <el-form-item v-if="!isEdit" label="附件" prop="file">
          <el-upload
            ref="uploadRef"
            :auto-upload="false"
            :on-change="handleFileChange"
            :show-file-list="false"
            accept=".zip"
          >
            <el-button type="primary">
              <el-icon><Upload /></el-icon>
              选择 ZIP 文件
            </el-button>
            <template #tip>
              <div class="el-upload__tip">
                只能上传 ZIP 格式的文件，最大 50MB
              </div>
            </template>
          </el-upload>
          <div v-if="form.file" class="file-info">
            <el-icon><Document /></el-icon>
            <span>{{ form.file.name }}</span>
            <el-button link type="danger" @click="form.file = null">
              <el-icon><Close /></el-icon>
              移除
            </el-button>
          </div>
        </el-form-item>
      </el-form>
      <template #footer>
        <el-button @click="dialogVisible = false">取消</el-button>
        <el-button type="primary" @click="handleSubmit" :loading="submitting">
          确定
        </el-button>
      </template>
    </el-dialog>
  </div>
</template>

<!-- 
  * EC Project Manager - Bug跟踪页面
  * 
  * @author 老鬼 <1156346325@qq.com>
  * @官网: https://junjie.laoguicom.top
  * @开源地址: https://gitee.com/Mr_laogui/easy-click-project-management
  * @version 1.0.0
  * @license MIT
  * @copyright (c) 2025 EC Project Manager
  * @description Bug跟踪页面组件
  *  - Bug列表展示
  *  - Bug搜索
  *  - Bug状态筛选
  *  - 创建Bug
  *  - 更新Bug
  *  - 更新Bug状态
  *  - 删除Bug
  *  - 下载Bug附件
  * 
  * 本项目遵循MIT开源协议，您可以自由使用、修改和分发本代码，但请保留上述版权信息。
  -->

<script setup lang="ts">
import { ref, onMounted, reactive } from 'vue';
import { useRoute } from 'vue-router';
import { ElMessage, ElMessageBox, type FormInstance, type FormRules, type UploadInstance } from 'element-plus';
import { projectApi } from '@/api/project';
import { bugApi } from '@/api/bug';
import { historyApi } from '@/api/history';
import type { Project, Bug } from '@/types/project';
import type { NewBug, UpdateBug } from '@/types/bug';
import dayjs from 'dayjs';

const route = useRoute();
const projects = ref<Project[]>([]);
const bugs = ref<Bug[]>([]);
const loading = ref(false);
const selectedProjectId = ref('');
const statusFilter = ref('');
const searchKeyword = ref('');
const dialogVisible = ref(false);
const isEdit = ref(false);
const editingBugId = ref('');
const submitting = ref(false);
const formRef = ref<FormInstance>();
const uploadRef = ref<UploadInstance>();

const form = reactive<NewBug & { file?: File | null }>({
  title: '',
  description: '',
  priority: 'Medium',
  file: null,
});

const rules: FormRules = {
  title: [
    { required: true, message: '请输入Bug标题', trigger: 'blur' },
    { min: 2, max: 200, message: '长度在 2 到 200 个字符', trigger: 'blur' },
  ],
  description: [
    { required: true, message: '请输入Bug描述', trigger: 'blur' },
  ],
  priority: [
    { required: true, message: '请选择优先级', trigger: 'change' },
  ],
};

const loadProjects = async () => {
  try {
    projects.value = await projectApi.list();
    if (projects.value.length > 0) {
      const projectId = route.query.projectId as string;
      selectedProjectId.value = projectId || projects.value[0].id;
      if (selectedProjectId.value) {
        loadBugs();
      }
    }
  } catch (error) {
    console.error('Failed to load projects:', error);
  }
};

const loadBugs = async () => {
  if (!selectedProjectId.value) return;

  loading.value = true;
  try {
    bugs.value = await bugApi.list(
      selectedProjectId.value,
      searchKeyword.value,
      statusFilter.value
    );
  } catch (error) {
    console.error('Failed to load bugs:', error);
  } finally {
    loading.value = false;
  }
};

const showCreateDialog = () => {
  if (!selectedProjectId.value) {
    ElMessage.warning('请先选择项目');
    return;
  }
  isEdit.value = false;
  editingBugId.value = '';
  form.title = '';
  form.description = '';
  form.priority = 'Medium';
  form.file = null;
  dialogVisible.value = true;
};

const showEditDialog = (bug: Bug) => {
  isEdit.value = true;
  editingBugId.value = bug.id;
  form.title = bug.title;
  form.description = bug.description || '';
  form.priority = bug.priority;
  form.file = null;
  dialogVisible.value = true;
};

const handleFileChange = (file: any) => {
  if (file.size > 50 * 1024 * 1024) {
    ElMessage.error('文件大小不能超过 50MB');
    return;
  }
  form.file = file.raw;
  ElMessage.success('文件已选择');
};

const handleSubmit = async () => {
  if (!formRef.value) return;

  await formRef.value.validate(async (valid) => {
    if (!valid) return;

    submitting.value = true;
    try {
      if (isEdit.value) {
        await bugApi.update(editingBugId.value, {
          title: form.title,
          description: form.description,
          priority: form.priority,
        } as UpdateBug);
        ElMessage.success('更新成功');
      } else {
        const bug = await bugApi.create(
          selectedProjectId.value,
          {
            title: form.title,
            description: form.description,
            priority: form.priority,
          } as NewBug,
          form.file || undefined
        );
        ElMessage.success('创建成功');

        await historyApi.create(selectedProjectId.value, {
          operation_type: 'create',
          resource_type: 'bug',
          resource_id: bug.id,
          resource_name: bug.title,
          operator: 'admin',
        });
      }
      dialogVisible.value = false;
      loadBugs();
    } catch (error) {
      console.error('Failed to submit:', error);
    } finally {
      submitting.value = false;
    }
  });
};

const handleStatusChange = async (bug: Bug, newStatus: string) => {
  if (bug.status === newStatus) return;

  try {
    await bugApi.updateStatus(bug.id, newStatus);
    ElMessage.success(`状态已更新为 ${newStatus}`);
    loadBugs();

    await historyApi.create(selectedProjectId.value, {
      operation_type: 'modify',
      resource_type: 'bug',
      resource_id: bug.id,
      resource_name: bug.title,
      operator: 'admin',
      details: { old_status: bug.status, new_status },
    });
  } catch (error) {
    console.error('Failed to update status:', error);
  }
};

const handleDownload = (bug: Bug) => {
  const url = bugApi.download(selectedProjectId.value, bug.id);
  window.open(url, '_blank');
};

const handleDelete = async (bug: Bug) => {
  try {
    await ElMessageBox.confirm(
      `确定删除Bug "${bug.title}" 吗？`,
      '警告',
      {
        confirmButtonText: '确定',
        cancelButtonText: '取消',
        type: 'warning',
      }
    );
    await bugApi.delete(bug.id);
    ElMessage.success('删除成功');
    loadBugs();

    await historyApi.create(selectedProjectId.value, {
      operation_type: 'delete',
      resource_type: 'bug',
      resource_id: bug.id,
      resource_name: bug.title,
      operator: 'admin',
    });
  } catch (error) {
    if (error !== 'cancel') {
      console.error('Failed to delete bug:', error);
    }
  }
};

const getStatusType = (status: string) => {
  const map: Record<string, any> = {
    'New': 'primary',
    'Fixed': 'success',
    'Rejected': 'danger',
  };
  return map[status] || '';
};

const getStatusText = (status: string) => {
  const map: Record<string, string> = {
    'New': '新建',
    'Fixed': '已修复',
    'Rejected': '已拒绝',
  };
  return map[status] || status;
};

const getPriorityType = (priority: string) => {
  const map: Record<string, any> = {
    'High': 'danger',
    'Medium': 'warning',
    'Low': 'info',
  };
  return map[priority] || '';
};

const getPriorityText = (priority: string) => {
  const map: Record<string, string> = {
    'High': '高',
    'Medium': '中',
    'Low': '低',
  };
  return map[priority] || priority;
};

const formatDate = (date: string) => {
  return dayjs(date).format('YYYY-MM-DD HH:mm:ss');
};

onMounted(() => {
  loadProjects();
});
</script>

<style scoped>
.bugs {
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

.action-buttons {
  display: flex;
  gap: 10px;
  align-items: center;
}
</style>
