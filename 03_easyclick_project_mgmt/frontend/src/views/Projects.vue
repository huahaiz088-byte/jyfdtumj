<template>
  <div class="projects">
    <el-card>
      <template #header>
        <div class="card-header">
          <el-input
            v-model="searchKeyword"
            placeholder="搜索项目名称"
            clearable
            style="width: 300px"
            @clear="loadProjects"
            @keyup.enter="loadProjects"
          >
            <template #prefix>
              <el-icon><Search /></el-icon>
            </template>
          </el-input>
          <el-button type="primary" @click="showCreateDialog">
            <el-icon><Plus /></el-icon>
            创建项目
          </el-button>
        </div>
      </template>

      <el-table :data="projects" v-loading="loading" stripe empty-text="暂无数据">
        <el-table-column prop="id" label="项目ID" width="360" />
        <el-table-column prop="name" label="项目名称" min-width="200" />
        <el-table-column prop="platform" label="平台" width="120">
          <template #default="{ row }">
            <el-tag :type="row.platform === 'android' ? 'primary' : 'success'">
              {{ row.platform === 'android' ? 'Android' : 'iOS' }}
            </el-tag>
          </template>
        </el-table-column>
        <el-table-column prop="status" label="状态" width="120">
          <template #default="{ row }">
            <el-tag :type="getStatusType(row.status)">
              {{ row.status }}
            </el-tag>
          </template>
        </el-table-column>
        <el-table-column prop="created_at" label="创建时间" width="180">
          <template #default="{ row }">
            {{ formatDate(row.created_at) }}
          </template>
        </el-table-column>
        <el-table-column label="操作" width="280" fixed="right">
          <template #default="{ row }">
            <el-button link type="primary" @click="goToDetail(row.id)">
              <el-icon><View /></el-icon>
              详情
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
      v-model="dialogVisible"
      :title="isEdit ? '编辑项目' : '创建项目'"
      width="500px"
    >
      <el-form :model="form" label-width="100px" :rules="rules" ref="formRef">
        <el-form-item label="项目名称" prop="name">
          <el-input v-model="form.name" placeholder="请输入项目名称" />
        </el-form-item>
        <el-form-item label="平台" prop="platform">
          <el-select v-model="form.platform" placeholder="请选择平台" :disabled="isEdit">
            <el-option label="Android" value="android" />
            <el-option label="iOS" value="ios" />
          </el-select>
        </el-form-item>
        <el-form-item v-if="isEdit" label="状态" prop="status">
          <el-select v-model="form.status" placeholder="请选择状态">
            <el-option label="进行" value="进行" />
            <el-option label="暂停" value="暂停" />
            <el-option label="维护" value="维护" />
            <el-option label="结束" value="结束" />
          </el-select>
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
  * EC Project Manager - 项目管理页面
  * 
  * @author 老鬼 <1156346325@qq.com>
  * @官网: https://junjie.laoguicom.top
  * @开源地址: https://gitee.com/Mr_laogui/easy-click-project-management
  * @version 1.0.0
  * @license MIT
  * @copyright (c) 2025 EC Project Manager
  * @description 项目管理页面组件
  *  - 项目列表展示
  *  - 项目搜索
  *  - 创建项目
  *  - 编辑项目
  *  - 删除项目
  *  - 查看项目详情
  * 
  * 本项目遵循MIT开源协议，您可以自由使用、修改和分发本代码，但请保留上述版权信息。
  -->

<script setup lang="ts">
import { ref, onMounted, reactive } from 'vue';
import { useRouter } from 'vue-router';
import { ElMessage, ElMessageBox, type FormInstance, type FormRules } from 'element-plus';
import { projectApi } from '@/api/project';
import { historyApi } from '@/api/history';
import type { Project, NewProject, UpdateProject } from '@/types/project';
import dayjs from 'dayjs';

const router = useRouter();
const projects = ref<Project[]>([]);
const loading = ref(false);
const searchKeyword = ref('');
const dialogVisible = ref(false);
const isEdit = ref(false);
const submitting = ref(false);
const formRef = ref<FormInstance>();

const form = reactive<NewProject & { status?: string }>({
  name: '',
  platform: 'android',
  status: '进行',
});

const rules: FormRules = {
  name: [
    { required: true, message: '请输入项目名称', trigger: 'blur' },
    { min: 2, max: 50, message: '长度在 2 到 50 个字符', trigger: 'blur' },
  ],
  platform: [
    { required: true, message: '请选择平台', trigger: 'change' },
  ],
  status: [
    { required: true, message: '请选择状态', trigger: 'change' },
  ],
};

const loadProjects = async () => {
  loading.value = true;
  try {
    projects.value = await projectApi.list(searchKeyword.value);
  } catch (error) {
    console.error('Failed to load projects:', error);
  } finally {
    loading.value = false;
  }
};

const showCreateDialog = () => {
  isEdit.value = false;
  form.name = '';
  form.platform = 'android';
  form.status = '进行';
  dialogVisible.value = true;
};

const showEditDialog = (project: Project) => {
  isEdit.value = true;
  form.name = project.name;
  form.platform = project.platform;
  form.status = project.status;
  dialogVisible.value = true;
};

const handleSubmit = async () => {
  if (!formRef.value) return;

  await formRef.value.validate(async (valid) => {
    if (!valid) return;

    submitting.value = true;
    try {
      if (isEdit.value) {
        await projectApi.update(projects.value[0].id, {
          name: form.name,
          status: form.status,
        } as UpdateProject);
        ElMessage.success('更新成功');
      } else {
        const project = await projectApi.create({
          name: form.name,
          platform: form.platform,
        } as NewProject);
        ElMessage.success('创建成功');
        
        await historyApi.create(project.id, {
          operation_type: 'create',
          resource_type: 'project',
          resource_id: project.id,
          resource_name: project.name,
          operator: 'admin',
        });
      }
      dialogVisible.value = false;
      loadProjects();
    } catch (error) {
      console.error('Failed to submit:', error);
    } finally {
      submitting.value = false;
    }
  });
};

const handleDelete = async (project: Project) => {
  try {
    await ElMessageBox.confirm(
      `确定删除项目 "${project.name}" 吗？此操作将同时删除该项目的所有数据（Bug、热更新、资源等），不可恢复！`,
      '警告',
      {
        confirmButtonText: '确定',
        cancelButtonText: '取消',
        type: 'warning',
      }
    );
    await projectApi.delete(project.id);
    ElMessage.success('删除成功');
    loadProjects();
  } catch (error) {
    if (error !== 'cancel') {
      console.error('Failed to delete project:', error);
    }
  }
};

const goToDetail = (id: string) => {
  router.push(`/projects/${id}`);
};

const getStatusType = (status: string) => {
  const map: Record<string, any> = {
    '进行': 'primary',
    '暂停': 'warning',
    '维护': 'success',
    '结束': 'info',
  };
  return map[status] || '';
};

const getProgressColor = (progress: number) => {
  if (progress < 30) return '#f56c6c';
  if (progress < 70) return '#e6a23c';
  return '#67c23a';
};

const formatDate = (date: string) => {
  return dayjs(date).format('YYYY-MM-DD HH:mm:ss');
};

onMounted(() => {
  loadProjects();
});
</script>

<style scoped>
.projects {
  padding: 20px;
}

.card-header {
  display: flex;
  justify-content: space-between;
  align-items: center;
}

.el-table {
  margin-top: 20px;
}
</style>
