<template>
  <PullToRefresh
    class="collection-workspace overview-workspace"
    :on-refresh="() => loadData(true)"
    :disabled="!app.isMobile"
  >
    <div
      class="workbench-content relative flex h-full flex-col overflow-y-auto custom-scrollbar"
    >
      <div v-if="loadError" class="py-12 text-center" role="alert">
        <p class="mb-3 text-sm text-secondary">工作台加载失败</p>
        <el-button @click="loadData()">重试</el-button>
      </div>
      <template v-else>
        <div class="workbench-toolbar">
          <div class="workbench-summary">
            <RouterLink to="/tasks">{{ stats.total }} 个任务</RouterLink>
            <RouterLink :to="{ name: 'tasks', query: { status: 'Running' } }"
              ><span class="status-dot bg-emerald-500"></span
              >{{ stats.running }} 个运行中</RouterLink
            >
            <RouterLink :to="{ name: 'tasks', query: { status: 'Failed' } }"
              ><span class="status-dot bg-rose-500"></span>今日失败
              {{ stats.failed_today }}</RouterLink
            >
          </div>
          <div class="flex items-center gap-2">
            <el-button type="primary" @click="workspace.openTaskCreateWindow()"
              ><span class="i-ep-plus mr-1"></span>新建任务</el-button
            >
          </div>
        </div>
        <div class="workbench-queues">
          <WorkbenchTaskSection
            title="需要处理"
            status="Failed"
            empty="没有失败任务"
            :tasks="failedTasks"
            :loading="loading"
          />
          <WorkbenchTaskSection
            title="正在运行"
            status="Running"
            empty="暂无运行任务"
            :tasks="runningTasks"
            :loading="loading"
          />
        </div>
        <div class="workbench-next">
          <span class="i-ep-clock text-primary"></span><span>下次执行</span
          ><strong>{{ nextRunTime }}</strong
          ><RouterLink to="/tasks"
            >管理计划<span class="i-ep-arrow-right"></span
          ></RouterLink>
        </div>
        <details
          class="workbench-monitor"
          @toggle="monitorOpen = ($event.target as HTMLDetailsElement).open"
        >
          <summary>系统与运行记录</summary>
          <div v-if="monitorOpen" class="space-y-4 pt-4">
            <div
              class="grid grid-cols-1 gap-4 xl:grid-cols-[minmax(0,1fr)_320px]"
            >
              <OverviewTrendChart :data="chartData" />
              <OverviewSystemCard
                :disk-percentage="diskPercentage"
                :loading="loading"
                :sys-info="sysInfo"
                @open-share="router.push('/share')"
                @open-tasks="router.push('/tasks')"
              />
            </div>
            <OverviewActivityFeed
              :activity="recentActivity"
              :is-mobile="app.isMobile"
              :loading="loading"
              @open-audit="
                router.push({ name: 'settings', query: { section: 'audit' } })
              "
            />
          </div>
        </details>
      </template>
    </div>
  </PullToRefresh>
</template>

<script setup lang="ts">
import { defineAsyncComponent, ref } from "vue";
import { useRouter } from "vue-router";
import { useAppStore } from "@/stores/app";
import { useWorkspaceStore } from "@/stores/workspace";
import PullToRefresh from "@/components/common/PullToRefresh.vue";
import OverviewActivityFeed from "./components/OverviewActivityFeed.vue";
import OverviewSystemCard from "./components/OverviewSystemCard.vue";
import WorkbenchTaskSection from "./components/WorkbenchTaskSection.vue";
import { useOverviewData } from "./composables/useOverviewData";

const OverviewTrendChart = defineAsyncComponent(
  () => import("./components/OverviewTrendChart.vue"),
);
const app = useAppStore();
const router = useRouter();
const workspace = useWorkspaceStore();
const monitorOpen = ref(false);
const {
  chartData,
  diskPercentage,
  loadData,
  loading,
  loadError,
  nextRunTime,
  recentActivity,
  stats,
  sysInfo,
  runningTasks,
  failedTasks,
} = useOverviewData();
</script>

<style scoped>
.workbench-content {
  min-height: 0;
  gap: 16px;
  padding: 0;
}
.workbench-toolbar {
  display: flex;
  justify-content: space-between;
  align-items: center;
  flex-wrap: wrap;
  gap: 12px;
  min-height: 56px;
  padding-block: 8px;
}
.workbench-summary {
  display: flex;
  flex-wrap: wrap;
  align-items: center;
  gap: 8px;
  color: var(--text-secondary);
  font-size: 13px;
}
.workbench-summary a {
  display: inline-flex;
  align-items: center;
  gap: 7px;
  min-height: 34px;
  padding: 0 12px;
  border: 1px solid var(--border-light);
  border-radius: 8px;
  background: var(--bg-card);
  text-decoration: none;
  color: var(--text-secondary);
  font-weight: 500;
  font-variant-numeric: tabular-nums;
  box-shadow: var(--shadow-sm);
  transition:
    border-color 0.14s ease,
    color 0.14s ease;
}
.workbench-summary a:hover {
  border-color: var(--border-base);
  color: var(--text-default);
}
.status-dot {
  width: 6px;
  height: 6px;
  border-radius: 50%;
}
.workbench-queues {
  display: grid;
  grid-template-columns: repeat(2, minmax(0, 1fr));
  gap: 16px;
}
.workbench-next {
  display: flex;
  align-items: center;
  flex-wrap: wrap;
  gap: 10px;
  padding: 12px 16px;
  border: 1px solid var(--border-light);
  border-radius: 10px;
  background: var(--bg-card);
  box-shadow: var(--shadow-surface);
  font-size: 13px;
}
.workbench-next a {
  display: inline-flex;
  align-items: center;
  gap: 4px;
  margin-left: auto;
  color: var(--el-color-primary);
  text-decoration: none;
  font-size: 12px;
  font-weight: 500;
  min-height: 32px;
}
.workbench-monitor {
  padding: 14px 16px;
  border: 1px solid var(--border-light);
  border-radius: 10px;
  background: var(--bg-card);
  box-shadow: var(--shadow-surface);
}
.workbench-monitor summary {
  cursor: pointer;
  font-size: 14px;
  font-weight: 500;
}
@media (max-width: 900px) {
  .workbench-queues {
    grid-template-columns: minmax(0, 1fr);
  }
}
@media (max-width: 768px) {
  .workbench-content {
    padding: 0 12px 12px;
  }
  .workbench-toolbar > div:last-child {
    width: 100%;
  }
  .workbench-toolbar .el-button {
    flex: 1;
    min-height: 44px;
  }
  .workbench-summary {
    gap: 12px;
  }
  .workbench-summary a {
    min-height: 44px;
  }
}

@container collection (max-width:900px) {
  .workbench-queues {
    grid-template-columns: minmax(0, 1fr);
  }
}
</style>
