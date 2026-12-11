<template>
  <div class="history">
    <el-card>
      <template #header>
        <div class="card-header">
          <el-select
            v-model="selectedProjectId"
            placeholder="请选择项目"
            style="width: 250px"
            @change="loadHistory"
          >
            <el-option
              v-for="project in projects"
              :key="project.id"
              :label="project.name"
              :value="project.id"
            />
          </el-select>
          <el-select
            v-model="resourceTypeFilter"
            placeholder="筛选资源类型"
            clearable
            style="width: 150px"
            @change="loadHistory"
          >
            <el-option label="全部" value="" />
            <el-option label="项目" value="project" />
            <el-option label="热更新" value="update" />
            <el-option label="Bug" value="bug" />
            <el-option label="资源" value="resource" />
          </el-select>
          <el-select
            v-model="operationTypeFilter"
            placeholder="筛选操作类型"
            clearable
            style="width: 150px"
            @change="loadHistory"
          >
            <el-option label="全部" value="" />
            <el-option label="创建" value="create" />
            <el-option label="上传" value="upload" />
            <el-option label="删除" value="delete" />
            <el-option label="修改" value="modify" />
            <el-option label="启用" value="enable" />
            <el-option label="禁用" value="disable" />
          </el-select>
          <el-button @click="loadHistory">
            <el-icon><Refresh /></el-icon>
            刷新
          </el-button>
        </div>
      </template>

      <el-timeline v-loading="loading">
        <el-timeline-item
          v-for="item in history"
          :key="item.id"
          :timestamp="formatDate(item.created_at)"
          placement="top"
        >
          <el-card class="history-card">
            <div class="history-header">
              <el-tag :type="getOperationTypeColor(item.operation_type)">
                {{ getOperationTypeLabel(item.operation_type) }}
              </el-tag>
              <el-tag :type="getResourceTypeColor(item.resource_type)" style="margin-left: 10px">
                {{ getResourceTypeLabel(item.resource_type) }}
              </el-tag>
              <span class="resource-name">{{ item.resource_name }}</span>
            </div>
            <div class="history-content">
              <div class="info-row">
                <span class="label">操作人：</span>
                <span class="value">{{ item.operator }}</span>
              </div>
              <div v-if="item.details" class="details-section">
                <el-divider content-position="left">详细信息</el-divider>
                <div v-for="(value, key) in item.details" :key="key" class="detail-item">
                  <span class="detail-key">{{ formatKey(key) }}：</span>
                  <span class="detail-value">{{ formatValue(value) }}</span>
                </div>
              </div>
            </div>
            <div class="history-actions">
              <el-button
                link
                type="danger"
                size="small"
                @click="handleDelete(item)"
              >
                <el-icon><Delete /></el-icon>
                删除记录
              </el-button>
            </div>
          </el-card>
        </el-timeline-item>
      </el-timeline>

      <el-empty v-if="!loading && history.length === 0" description="暂无历史记录" />
    </el-card>
  </div>
</template>

<!-- 
  * EC Project Manager - 操作历史页面
  * 
  * @author 老鬼 <1156346325@qq.com>
  * @官网: https://junjie.laoguicom.top
  * @开源地址: https://gitee.com/Mr_laogui/easy-click-project-management
  * @version 1.0.0
  * @license MIT
  * @copyright (c) 2025 EC Project Manager
  * @description 操作历史页面组件
  *  - 操作历史列表展示
  *  - 按资源类型筛选
  *  - 按操作类型筛选
  *  - 删除操作历史记录
  * 
  * 本项目遵循MIT开源协议，您可以自由使用、修改和分发本代码，但请保留上述版权信息。
  -->

<script setup lang="ts">
import { ref, onMounted } from 'vue';
import { useRoute } from 'vue-router';
import { ElMessage, ElMessageBox } from 'element-plus';
import { projectApi } from '@/api/project';
import { historyApi } from '@/api/history';
import type { Project } from '@/types/project';
import type { OperationHistory } from '@/types/history';
import dayjs from 'dayjs';

const route = useRoute();
const projects = ref<Project[]>([]);
const history = ref<OperationHistory[]>([]);
const loading = ref(false);
const selectedProjectId = ref('');
const resourceTypeFilter = ref<string | undefined>(undefined);
const operationTypeFilter = ref<string | undefined>(undefined);

const loadProjects = async () => {
  try {
    projects.value = await projectApi.list();
    if (projects.value.length > 0) {
      const projectId = route.query.projectId as string;
      selectedProjectId.value = projectId || projects.value[0].id;
      if (selectedProjectId.value) {
        loadHistory();
      }
    }
  } catch (error) {
    console.error('Failed to load projects:', error);
  }
};

const loadHistory = async () => {
  if (!selectedProjectId.value) return;

  loading.value = true;
  try {
    history.value = await historyApi.list(
      selectedProjectId.value,
      resourceTypeFilter.value,
      operationTypeFilter.value
    );
  } catch (error) {
    console.error('Failed to load history:', error);
  } finally {
    loading.value = false;
  }
};

const handleDelete = async (item: OperationHistory) => {
  try {
    await ElMessageBox.confirm(
      '确定删除这条历史记录吗？',
      '警告',
      {
        confirmButtonText: '确定',
        cancelButtonText: '取消',
        type: 'warning',
      }
    );
    await historyApi.delete(item.id);
    ElMessage.success('删除成功');
    loadHistory();
  } catch (error) {
    if (error !== 'cancel') {
      console.error('Failed to delete history:', error);
    }
  }
};

const getOperationTypeLabel = (type: string) => {
  const map: Record<string, string> = {
    'create': '创建',
    'upload': '上传',
    'delete': '删除',
    'modify': '修改',
    'enable': '启用',
    'disable': '禁用',
  };
  return map[type] || type;
};

const getOperationTypeColor = (type: string) => {
  const map: Record<string, any> = {
    'create': 'success',
    'upload': 'primary',
    'delete': 'danger',
    'modify': 'warning',
    'enable': 'success',
    'disable': 'info',
  };
  return map[type] || '';
};

const getResourceTypeLabel = (type: string) => {
  const map: Record<string, string> = {
    'project': '项目',
    'update': '热更新',
    'bug': 'Bug',
    'resource': '资源',
  };
  return map[type] || type;
};

const getResourceTypeColor = (type: string) => {
  const map: Record<string, any> = {
    'project': 'primary',
    'update': 'success',
    'bug': 'danger',
    'resource': 'warning',
  };
  return map[type] || '';
};

const formatKey = (key: string) => {
  const map: Record<string, string> = {
    'dialog': '对话框提示',
    'force': '强制更新',
    'download_timeout': '下载超时',
    'file_size': '文件大小',
    'old_status': '旧状态',
    'new_status': '新状态',
  };
  return map[key] || key;
};

const formatValue = (value: any) => {
  if (typeof value === 'boolean') {
    return value ? '是' : '否';
  }
  if (typeof value === 'number') {
    return value.toString();
  }
  return value;
};

const formatDate = (date: string) => {
  return dayjs(date).format('YYYY-MM-DD HH:mm:ss');
};

onMounted(() => {
  loadProjects();
});
</script>

<style scoped>
.history {
  padding: 20px;
}

.card-header {
  display: flex;
  gap: 10px;
  align-items: center;
}

.el-timeline {
  margin-top: 20px;
  padding-left: 10px;
}

.history-card {
  margin-bottom: 10px;
}

.history-header {
  display: flex;
  align-items: center;
  margin-bottom: 15px;
}

.resource-name {
  margin-left: 10px;
  font-weight: bold;
  color: #303133;
}

.history-content {
  margin-bottom: 15px;
}

.info-row {
  display: flex;
  align-items: center;
  margin-bottom: 10px;
}

.label {
  color: #909399;
  margin-right: 10px;
}

.value {
  color: #303133;
  font-weight: 500;
}

.details-section {
  margin-top: 15px;
  padding-top: 15px;
  border-top: 1px solid #e6e6e6;
}

.detail-item {
  display: flex;
  margin-bottom: 8px;
  font-size: 14px;
}

.detail-key {
  color: #909399;
  min-width: 120px;
}

.detail-value {
  color: #303133;
  font-weight: 500;
}

.history-actions {
  display: flex;
  justify-content: flex-end;
  padding-top: 10px;
  border-top: 1px solid #e6e6e6;
}
</style>
