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
            <RouterLink to="/tasks" class="workbench-stat">
              <span class="workbench-stat-value">{{ stats.total }}</span>
              <span class="workbench-stat-label">全部任务</span>
            </RouterLink>
            <RouterLink
              :to="{ name: 'tasks', query: { status: 'Running' } }"
              class="workbench-stat"
            >
              <span class="workbench-stat-value">{{ stats.running }}</span>
              <span class="workbench-stat-label">
                <span class="status-dot bg-emerald-500"></span>运行中
              </span>
            </RouterLink>
            <RouterLink
              :to="{ name: 'tasks', query: { status: 'Failed' } }"
              class="workbench-stat"
            >
              <span class="workbench-stat-value">{{ stats.failed_today }}</span>
              <span class="workbench-stat-label">
                <span class="status-dot bg-rose-500"></span>今日失败
              </span>
            </RouterLink>
          </div>
          <div class="workbench-toolbar-actions flex items-center gap-2">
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
          <div class="workbench-next-main">
            <span class="workbench-next-icon" aria-hidden="true">
              <span class="i-ep-clock"></span>
            </span>
            <div class="workbench-next-copy">
              <span class="workbench-next-label">下次执行</span>
              <strong class="workbench-next-time">{{ nextRunTime }}</strong>
            </div>
          </div>
          <RouterLink to="/tasks" class="workbench-next-link"
            >管理计划<span class="i-ep-arrow-right"></span
          ></RouterLink>
        </div>
        <details
          class="workbench-monitor"
          @toggle="monitorOpen = ($event.target as HTMLDetailsElement).open"
        >
          <summary class="workbench-monitor-summary">
            <span class="workbench-monitor-title">
              <span
                class="i-ep-data-analysis text-primary"
                aria-hidden="true"
              ></span>
              <span>系统与运行记录</span>
            </span>
            <span
              class="workbench-monitor-chevron i-ep-arrow-down"
              aria-hidden="true"
            ></span>
          </summary>
          <div v-if="monitorOpen" class="space-y-3 pt-3 md:space-y-4 md:pt-4">
            <div
              class="grid grid-cols-1 gap-3 md:gap-4 xl:grid-cols-[minmax(0,1fr)_320px]"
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
.workbench-stat {
  display: inline-flex;
  align-items: center;
  gap: 6px;
  min-height: 36px;
  padding: 0 12px;
  border: 1px solid var(--border-light);
  border-radius: var(--radius-md);
  background: var(--bg-card);
  text-decoration: none;
  color: var(--text-secondary);
  box-shadow: var(--shadow-sm);
  transition:
    border-color 0.14s ease,
    color 0.14s ease;
}
.workbench-stat:hover {
  border-color: var(--border-base);
  color: var(--text-default);
}
.workbench-stat-value {
  font-size: 13px;
  font-weight: 600;
  color: var(--text-default);
  font-variant-numeric: tabular-nums;
}
.workbench-stat-label {
  display: inline-flex;
  align-items: center;
  gap: 5px;
  font-size: 12px;
  font-weight: 500;
  white-space: nowrap;
}
.status-dot {
  width: 6px;
  height: 6px;
  flex-shrink: 0;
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
  justify-content: space-between;
  gap: 12px;
  padding: 12px 16px;
  border: 1px solid var(--border-light);
  border-radius: var(--radius-md);
  background: var(--bg-card);
  box-shadow: var(--shadow-surface);
  font-size: 13px;
}
.workbench-next-main {
  display: flex;
  align-items: center;
  gap: 10px;
  min-width: 0;
}
.workbench-next-icon {
  display: inline-flex;
  align-items: center;
  justify-content: center;
  width: 30px;
  height: 30px;
  flex-shrink: 0;
  border: 1px solid var(--accent-subtle-border);
  border-radius: var(--radius-sm);
  background: var(--accent-subtle-bg);
  color: var(--accent-subtle-text);
  font-size: 15px;
}
.workbench-next-copy {
  display: flex;
  align-items: baseline;
  gap: 8px;
  min-width: 0;
}
.workbench-next-label {
  flex-shrink: 0;
  color: var(--text-secondary);
  font-size: 12px;
}
.workbench-next-time {
  min-width: 0;
  color: var(--text-default);
  font-size: 13px;
  font-weight: 600;
  font-variant-numeric: tabular-nums;
}
.workbench-next-link {
  display: inline-flex;
  align-items: center;
  gap: 4px;
  flex-shrink: 0;
  margin-left: auto;
  color: var(--el-color-primary);
  text-decoration: none;
  font-size: 12px;
  font-weight: 500;
  min-height: 32px;
}
.workbench-monitor {
  overflow: hidden;
  border: 1px solid var(--border-light);
  border-radius: var(--radius-md);
  background: var(--bg-card);
  box-shadow: var(--shadow-surface);
  padding: 0 16px 14px;
}
.workbench-monitor:not([open]) {
  padding-bottom: 0;
}
.workbench-monitor-summary {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 12px;
  min-height: 46px;
  cursor: pointer;
  list-style: none;
  font-size: 14px;
  font-weight: 600;
  color: var(--text-default);
}
.workbench-monitor-summary::-webkit-details-marker {
  display: none;
}
.workbench-monitor-title {
  display: inline-flex;
  align-items: center;
  gap: 8px;
  min-width: 0;
}
.workbench-monitor-chevron {
  flex-shrink: 0;
  font-size: 13px;
  color: var(--text-muted);
  transition: transform 0.16s ease-out;
}
.workbench-monitor[open] .workbench-monitor-chevron {
  transform: rotate(180deg);
}
@media (max-width: 900px) {
  .workbench-queues {
    grid-template-columns: minmax(0, 1fr);
  }
}
@media (max-width: 768px) {
  .workbench-content {
    gap: 12px;
    padding: 12px 12px 20px;
  }
  .workbench-toolbar {
    gap: 10px;
    min-height: 0;
    padding-block: 0;
  }
  .workbench-summary {
    display: grid;
    grid-template-columns: repeat(3, minmax(0, 1fr));
    gap: 8px;
    width: 100%;
  }
  .workbench-stat {
    flex-direction: column;
    justify-content: center;
    gap: 3px;
    min-width: 0;
    min-height: 62px;
    padding: 10px 8px;
    text-align: center;
  }
  .workbench-stat-value {
    font-size: 18px;
    font-weight: 700;
    line-height: 1.2;
  }
  .workbench-stat-label {
    font-size: 11px;
    color: var(--text-secondary);
  }
  .workbench-toolbar-actions {
    width: 100%;
  }
  .workbench-toolbar-actions .el-button {
    flex: 1;
    height: 42px;
    min-height: 42px;
    border-radius: var(--radius-md);
  }
  .workbench-next {
    flex-wrap: nowrap;
    padding: 12px 14px;
  }
  .workbench-next-copy {
    flex-direction: column;
    align-items: flex-start;
    gap: 2px;
  }
  .workbench-next-label {
    font-size: 11px;
    color: var(--text-muted);
  }
  .workbench-next-time {
    max-width: 100%;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  .workbench-monitor {
    padding: 0 12px 12px;
  }
  .workbench-monitor:not([open]) {
    padding-bottom: 0;
  }
  .workbench-monitor-summary {
    min-height: 48px;
    font-size: 13px;
  }
}

@container collection (max-width:900px) {
  .workbench-queues {
    grid-template-columns: minmax(0, 1fr);
  }
}
</style>
