<template>
  <div class="project-detail">
    <div class="page-header">
      <el-button link @click="goBack">
        <el-icon><ArrowLeft /></el-icon>
        返回
      </el-button>
      <span class="page-title">{{ project?.name || '项目详情' }}</span>
    </div>

    <el-row :gutter="20" style="margin-top: 20px">
      <el-col :span="12">
        <el-card>
          <template #header>
            <div class="card-header">
              <span>基本信息</span>
            </div>
          </template>
          <el-descriptions :column="1" border v-if="project">
            <el-descriptions-item label="项目名称">
              {{ project.name }}
            </el-descriptions-item>
            <el-descriptions-item label="平台">
              <el-tag :type="project.platform === 'android' ? 'primary' : 'success'">
                {{ project.platform === 'android' ? 'Android' : 'iOS' }}
              </el-tag>
            </el-descriptions-item>
            <el-descriptions-item label="状态">
              <el-tag :type="getStatusType(project.status)">
                {{ project.status }}
              </el-tag>
            </el-descriptions-item>
            <el-descriptions-item label="进度">
              <el-progress :percentage="project.progress" :color="getProgressColor(project.progress)" />
            </el-descriptions-item>
            <el-descriptions-item label="创建时间">
              {{ formatDate(project.created_at) }}
            </el-descriptions-item>
          </el-descriptions>
        </el-card>
      </el-col>
      <el-col :span="12">
        <el-card>
          <template #header>
            <div class="card-header">
              <span>统计数据</span>
            </div>
          </template>
          <div class="stats-container" v-if="stats">
            <div class="stat-item">
              <el-icon class="stat-icon" color="#409eff"><Document /></el-icon>
              <div class="stat-info">
                <div class="stat-value">{{ stats.total_bugs }}</div>
                <div class="stat-label">总Bug数</div>
              </div>
            </div>
            <div class="stat-item">
              <el-icon class="stat-icon" color="#67c23a"><CircleCheck /></el-icon>
              <div class="stat-info">
                <div class="stat-value">{{ stats.fixed_bugs }}</div>
                <div class="stat-label">已修复</div>
              </div>
            </div>
            <div class="stat-item">
              <el-icon class="stat-icon" color="#e6a23c"><Upload /></el-icon>
              <div class="stat-info">
                <div class="stat-value">{{ stats.total_updates }}</div>
                <div class="stat-label">热更新数</div>
              </div>
            </div>
            <div class="stat-item">
              <el-icon class="stat-icon" color="#f56c6c"><Folder /></el-icon>
              <div class="stat-info">
                <div class="stat-value">{{ stats.total_resources }}</div>
                <div class="stat-label">资源数</div>
              </div>
            </div>
          </div>
        </el-card>
      </el-col>
    </el-row>

    <el-row :gutter="20" style="margin-top: 20px">
      <el-col :span="24">
        <el-card>
          <template #header>
            <div class="card-header">
              <span>Bug状态分布</span>
            </div>
          </template>
          <div class="bug-stats" v-if="stats">
            <div class="bug-stat">
              <div class="bug-value" style="color: #409eff">{{ stats.new_bugs }}</div>
              <div class="bug-label">新建</div>
            </div>
            <div class="bug-stat">
              <div class="bug-value" style="color: #67c23a">{{ stats.fixed_bugs }}</div>
              <div class="bug-label">已修复</div>
            </div>
            <div class="bug-stat">
              <div class="bug-value" style="color: #f56c6c">{{ stats.rejected_bugs }}</div>
              <div class="bug-label">已拒绝</div>
            </div>
          </div>
        </el-card>
      </el-col>
    </el-row>

    <el-row :gutter="20" style="margin-top: 20px">
      <el-col :span="24">
        <el-card>
          <template #header>
            <div class="card-header">
              <span>快速操作</span>
            </div>
          </template>
          <div class="quick-actions">
            <el-button type="primary" @click="goToBugs">
              <el-icon>
                <svg viewBox="0 0 24 24" width="1em" height="1em">
                  <path fill="currentColor" d="M20 8h-2.81c-.45-.78-1.07-1.45-1.82-1.96L17 4.41 15.59 3l-2.17 2.17C12.96 5.06 12.49 5 12 5c-.49 0-.96.06-1.41.17L8.41 3 7 4.41l1.62 1.63C7.88 6.55 7.26 7.22 6.81 8H4v2h2.09c-.05.33-.09.66-.09 1v1H4v2h2v1c0 .34.04.67.09 1H4v2h2.81c1.04 1.79 2.97 3 5.19 3s4.15-1.21 5.19-3H20v-2h-2.09c.05-.33.09-.66.09-1v-1h2v-2h-2v-1c0-.34-.04-.67-.09-1H20V8zm-6 8h-4v-2h4v2zm0-4h-4v-2h4v2z"/>
                </svg>
              </el-icon>
              查看Bug
            </el-button>
            <el-button type="success" @click="goToHotUpdates">
              <el-icon><Upload /></el-icon>
              管理热更新
            </el-button>
            <el-button type="warning" @click="goToResources">
              <el-icon><Document /></el-icon>
              管理资源
            </el-button>
            <el-button type="info" @click="goToHistory">
              <el-icon><Clock /></el-icon>
              查看历史
            </el-button>
          </div>
        </el-card>
      </el-col>
    </el-row>
  </div>
</template>

<!-- 
  * EC Project Manager - 项目详情页面
  * 
  * @author 老鬼 <1156346325@qq.com>
  * @官网: https://junjie.laoguicom.top
  * @开源地址: https://gitee.com/Mr_laogui/easy-click-project-management
  * @version 1.0.0
  * @license MIT
  * @copyright (c) 2025 EC Project Manager
  * @description 项目详情页面组件
  *  - 显示项目基本信息
  *  - 显示项目统计数据
  *  - 编辑项目信息
  *  - 删除项目
  * 
  * 本项目遵循MIT开源协议，您可以自由使用、修改和分发本代码，但请保留上述版权信息。
  -->

<script setup lang="ts">
import { ref, onMounted } from 'vue';
import { useRoute, useRouter } from 'vue-router';
import { ElMessage } from 'element-plus';
import { projectApi } from '@/api/project';
import type { Project, ProjectStats } from '@/types/project';
import dayjs from 'dayjs';

const route = useRoute();
const router = useRouter();
const project = ref<Project | null>(null);
const stats = ref<ProjectStats | null>(null);
const loading = ref(false);

const loadProject = async () => {
  const id = route.params.id as string;
  loading.value = true;
  try {
    project.value = await projectApi.get(id);
  } catch (error) {
    console.error('Failed to load project:', error);
    ElMessage.error('加载项目失败');
  } finally {
    loading.value = false;
  }
};

const loadStats = async () => {
  const id = route.params.id as string;
  try {
    stats.value = await projectApi.getStats(id);
  } catch (error) {
    console.error('Failed to load stats:', error);
  }
};

const goBack = () => {
  router.back();
};

const goToBugs = () => {
  router.push(`/bugs?projectId=${route.params.id}`);
};

const goToHotUpdates = () => {
  router.push(`/hot-updates?projectId=${route.params.id}`);
};

const goToResources = () => {
  router.push(`/resources?projectId=${route.params.id}`);
};

const goToHistory = () => {
  router.push(`/history?projectId=${route.params.id}`);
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
  loadProject();
  loadStats();
});
</script>

<style scoped>
.project-detail {
  padding: 20px;
}

.page-header {
  display: flex;
  align-items: center;
  gap: 15px;
  margin-bottom: 20px;
  padding: 10px 0;
}

.page-title {
  font-size: 18px;
  font-weight: bold;
  color: #303133;
}

.card-header {
  font-size: 16px;
  font-weight: bold;
}

.stats-container {
  display: grid;
  grid-template-columns: repeat(2, 1fr);
  gap: 20px;
}

.stat-item {
  display: flex;
  align-items: center;
  gap: 15px;
  padding: 20px;
  border-radius: 8px;
  background-color: #f5f7fa;
}

.stat-icon {
  font-size: 36px;
}

.stat-info {
  flex: 1;
}

.stat-value {
  font-size: 28px;
  font-weight: bold;
  color: #303133;
}

.stat-label {
  font-size: 14px;
  color: #909399;
  margin-top: 5px;
}

.bug-stats {
  display: flex;
  justify-content: space-around;
  padding: 20px;
}

.bug-stat {
  text-align: center;
}

.bug-value {
  font-size: 32px;
  font-weight: bold;
  margin-bottom: 10px;
}

.bug-label {
  font-size: 14px;
  color: #909399;
}

.quick-actions {
  display: flex;
  gap: 15px;
  flex-wrap: wrap;
}
</style>
