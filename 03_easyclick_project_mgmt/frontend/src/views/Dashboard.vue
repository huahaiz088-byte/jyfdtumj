<template>
  <div class="dashboard">
    <el-row :gutter="20">
      <el-col :span="6">
        <el-card class="stat-card">
          <div class="stat-content">
            <el-icon class="stat-icon" color="#409eff"><Folder /></el-icon>
            <div class="stat-info">
              <div class="stat-value">{{ stats.total_projects }}</div>
              <div class="stat-label">总项目数</div>
            </div>
          </div>
        </el-card>
      </el-col>
      <el-col :span="6">
        <el-card class="stat-card">
          <div class="stat-content">
            <el-icon class="stat-icon" color="#67c23a"><Document /></el-icon>
            <div class="stat-info">
              <div class="stat-value">{{ stats.total_bugs }}</div>
              <div class="stat-label">总Bug数</div>
            </div>
          </div>
        </el-card>
      </el-col>
      <el-col :span="6">
        <el-card class="stat-card">
          <div class="stat-content">
            <el-icon class="stat-icon" color="#e6a23c"><Upload /></el-icon>
            <div class="stat-info">
              <div class="stat-value">{{ stats.total_updates }}</div>
              <div class="stat-label">热更新总数</div>
            </div>
          </div>
        </el-card>
      </el-col>
      <el-col :span="6">
        <el-card class="stat-card">
          <div class="stat-content">
            <el-icon class="stat-icon" color="#f56c6c"><CircleCheck /></el-icon>
            <div class="stat-info">
              <div class="stat-value">{{ stats.enabled_updates }}</div>
              <div class="stat-label">启用版本数</div>
            </div>
          </div>
        </el-card>
      </el-col>
    </el-row>

    <el-row :gutter="20" style="margin-top: 20px">
      <el-col :span="12">
        <el-card>
          <template #header>
            <div class="card-header">
              <span>项目平台分布</span>
            </div>
          </template>
          <div class="chart-container">
            <el-row :gutter="20">
              <el-col :span="12">
                <div class="platform-stat">
                  <el-icon class="platform-icon" color="#409eff"><Monitor /></el-icon>
                  <div class="platform-info">
                    <div class="platform-label">Android</div>
                    <div class="platform-value">{{ stats.android_projects }}</div>
                  </div>
                </div>
              </el-col>
              <el-col :span="12">
                <div class="platform-stat">
                  <el-icon class="platform-icon" color="#67c23a"><Iphone /></el-icon>
                  <div class="platform-info">
                    <div class="platform-label">iOS</div>
                    <div class="platform-value">{{ stats.ios_projects }}</div>
                  </div>
                </div>
              </el-col>
            </el-row>
          </div>
        </el-card>
      </el-col>
      <el-col :span="12">
        <el-card>
          <template #header>
            <div class="card-header">
              <span>Bug状态分布</span>
            </div>
          </template>
          <div class="chart-container">
            <el-row :gutter="20">
              <el-col :span="8">
                <div class="bug-stat">
                  <div class="bug-value" style="color: #409eff">{{ stats.new_bugs }}</div>
                  <div class="bug-label">新建</div>
                </div>
              </el-col>
              <el-col :span="8">
                <div class="bug-stat">
                  <div class="bug-value" style="color: #67c23a">{{ stats.fixed_bugs }}</div>
                  <div class="bug-label">已修复</div>
                </div>
              </el-col>
              <el-col :span="8">
                <div class="bug-stat">
                  <div class="bug-value" style="color: #f56c6c">{{ stats.rejected_bugs }}</div>
                  <div class="bug-label">已拒绝</div>
                </div>
              </el-col>
            </el-row>
          </div>
        </el-card>
      </el-col>
    </el-row>

    <el-row :gutter="20" style="margin-top: 20px">
      <el-col :span="24">
        <el-card>
          <template #header>
            <div class="card-header">
              <span>项目状态分布</span>
            </div>
          </template>
          <div class="chart-container">
            <el-row :gutter="20">
              <el-col :span="6">
                <div class="status-stat">
                  <div class="status-dot" style="background-color: #409eff"></div>
                  <div class="status-info">
                    <div class="status-label">进行中</div>
                    <div class="status-value">{{ stats.in_progress_projects }}</div>
                  </div>
                </div>
              </el-col>
              <el-col :span="6">
                <div class="status-stat">
                  <div class="status-dot" style="background-color: #e6a23c"></div>
                  <div class="status-info">
                    <div class="status-label">暂停</div>
                    <div class="status-value">{{ stats.paused_projects }}</div>
                  </div>
                </div>
              </el-col>
              <el-col :span="6">
                <div class="status-stat">
                  <div class="status-dot" style="background-color: #67c23a"></div>
                  <div class="status-info">
                    <div class="status-label">维护中</div>
                    <div class="status-value">{{ stats.maintenance_projects }}</div>
                  </div>
                </div>
              </el-col>
              <el-col :span="6">
                <div class="status-stat">
                  <div class="status-dot" style="background-color: #909399"></div>
                  <div class="status-info">
                    <div class="status-label">结束</div>
                    <div class="status-value">{{ stats.completed_projects }}</div>
                  </div>
                </div>
              </el-col>
            </el-row>
          </div>
        </el-card>
      </el-col>
    </el-row>
  </div>
</template>

<!-- 
  * EC Project Manager - 仪表盘页面
  * 
  * @author 老鬼 <1156346325@qq.com>
  * @官网: https://junjie.laoguicom.top
  * @开源地址: https://gitee.com/Mr_laogui/easy-click-project-management
  * @version 1.0.0
  * @license MIT
  * @copyright (c) 2025 EC Project Manager
  * @description 仪表盘页面组件
  *  - 显示项目统计
  *  - 显示Bug统计
  *  - 显示热更新统计
  *  - 显示资源统计
  * 
  * 本项目遵循MIT开源协议，您可以自由使用、修改和分发本代码，但请保留上述版权信息。
  -->

<script setup lang="ts">
import { ref, onMounted } from 'vue';
import { projectApi } from '@/api/project';
import type { DashboardStats } from '@/types/project';

const stats = ref<DashboardStats>({
  total_projects: 0,
  android_projects: 0,
  ios_projects: 0,
  total_bugs: 0,
  new_bugs: 0,
  fixed_bugs: 0,
  rejected_bugs: 0,
  in_progress_projects: 0,
  paused_projects: 0,
  maintenance_projects: 0,
  completed_projects: 0,
  total_updates: 0,
  enabled_updates: 0,
});

const loadStats = async () => {
  try {
    const data = (await projectApi.getDashboardStats()) as unknown as DashboardStats;
    stats.value = data;
  } catch (error) {
    console.error('Failed to load dashboard stats:', error);
  }
};

onMounted(() => {
  loadStats();
});
</script>

<style scoped>
.dashboard {
  padding: 20px;
}

.stat-card {
  margin-bottom: 20px;
}

.stat-content {
  display: flex;
  align-items: center;
  gap: 20px;
}

.stat-icon {
  font-size: 48px;
}

.stat-info {
  flex: 1;
}

.stat-value {
  font-size: 32px;
  font-weight: bold;
  color: #303133;
}

.stat-label {
  font-size: 14px;
  color: #909399;
  margin-top: 5px;
}

.card-header {
  font-size: 16px;
  font-weight: bold;
}

.chart-container {
  padding: 20px 0;
}

.platform-stat,
.bug-stat,
.status-stat {
  display: flex;
  align-items: center;
  gap: 15px;
  padding: 20px;
  border-radius: 8px;
  background-color: #f5f7fa;
}

.platform-icon {
  font-size: 36px;
}

.platform-info,
.bug-stat,
.status-info {
  flex: 1;
}

.platform-label,
.bug-label,
.status-label {
  font-size: 14px;
  color: #909399;
}

.platform-value,
.bug-value,
.status-value {
  font-size: 28px;
  font-weight: bold;
  color: #303133;
  margin-top: 5px;
}

.status-dot {
  width: 12px;
  height: 12px;
  border-radius: 50%;
}
</style>
