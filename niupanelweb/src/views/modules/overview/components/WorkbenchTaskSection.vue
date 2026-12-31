<template>
  <section class="workbench-section">
    <div class="workbench-section-header">
      <div class="workbench-section-title">
        <span
          class="shrink-0 text-sm"
          :class="
            status === 'Failed'
              ? 'i-ep-warning-filled text-rose-500'
              : 'i-ep-video-play text-emerald-500'
          "
          aria-hidden="true"
        ></span>
        <h2>{{ title }}</h2>
        <span v-if="tasks.length > 0" class="workbench-section-count">
          {{ tasks.length }}
        </span>
      </div>
      <RouterLink :to="{ name: 'tasks', query: { status } }"
        >查看全部<span class="i-ep-arrow-right"></span
      ></RouterLink>
    </div>
    <div v-if="loading" class="p-4"><el-skeleton :rows="2" animated /></div>
    <p v-else-if="!tasks.length" class="workbench-empty">{{ empty }}</p>
    <div v-else class="workbench-task-list">
      <div v-for="task in tasks" :key="task.id" class="workbench-task">
        <span
          class="h-2 w-2 shrink-0 rounded-full"
          :class="getStatusDotClass(task)"
        ></span>
        <RouterLink
          :to="{ name: 'tasks', query: { task: task.id } }"
          class="min-w-0 flex-1"
        >
          <span class="block truncate text-[13px] font-semibold md:text-sm">{{
            task.name
          }}</span>
          <span class="block truncate text-xs text-muted"
            >{{
              task.env_type === "node"
                ? "Node.js"
                : task.env_type === "python"
                  ? "Python"
                  : "Shell"
            }}
            · {{ task.description || task.path }}</span
          >
        </RouterLink>
        <button
          type="button"
          class="workbench-row-action"
          :aria-label="`查看${task.name}日志`"
          @click="workspace.openTaskLogWindow(task)"
        >
          <span class="i-ep-document"></span><span>日志</span>
        </button>
      </div>
    </div>
  </section>
</template>

<script setup lang="ts">
import type { Task } from "@/types";
import { useWorkspaceStore } from "@/stores/workspace";
import { getStatusDotClass } from "@/composables/useTaskPresentation";
defineProps<{
  title: string;
  status: string;
  empty: string;
  tasks: Task[];
  loading: boolean;
}>();
const workspace = useWorkspaceStore();
</script>

<style scoped>
.workbench-section {
  min-width: 0;
  border: 1px solid var(--border-light);
  border-radius: var(--radius-md);
  background: var(--bg-card);
  box-shadow: var(--shadow-surface);
  overflow: hidden;
}
.workbench-section-header {
  display: flex;
  justify-content: space-between;
  align-items: center;
  padding: 10px 16px;
  gap: 12px;
  border-bottom: 1px solid var(--border-light);
  background: var(--bg-subtle);
}
.workbench-section-title {
  display: inline-flex;
  align-items: center;
  gap: 7px;
  min-width: 0;
}
.workbench-section-header h2 {
  margin: 0;
  font-size: 13px;
  font-weight: 600;
  color: var(--text-default);
}
.workbench-section-count {
  display: inline-flex;
  align-items: center;
  justify-content: center;
  min-width: 20px;
  height: 18px;
  padding: 0 6px;
  border: 1px solid var(--border-light);
  border-radius: var(--radius-sm);
  background: var(--bg-card);
  color: var(--text-secondary);
  font-size: 11px;
  font-weight: 600;
  font-variant-numeric: tabular-nums;
}
.workbench-section-header a {
  display: inline-flex;
  align-items: center;
  gap: 3px;
  flex-shrink: 0;
  font-size: 12px;
  color: var(--el-color-primary);
  text-decoration: none;
  min-height: 28px;
}
.workbench-empty {
  margin: 0;
  padding: 24px 16px;
  text-align: center;
  color: var(--text-muted);
  font-size: 12px;
}
.workbench-task {
  display: flex;
  align-items: center;
  gap: 12px;
  min-height: 64px;
  padding: 12px 16px;
  border-bottom: 1px solid var(--border-light);
  font-size: 14px;
}
.workbench-task:last-child {
  border-bottom: 0;
}
.workbench-task a {
  color: inherit;
  text-decoration: none;
  line-height: 1.5;
}
.workbench-task a:hover {
  color: var(--el-color-primary);
}
.workbench-row-action {
  display: inline-flex;
  align-items: center;
  justify-content: center;
  gap: 5px;
  flex-shrink: 0;
  min-height: 36px;
  padding: 0 10px;
  border: 1px solid var(--border-light);
  border-radius: var(--radius-sm);
  background: var(--bg-subtle);
  color: var(--el-color-primary);
  font-size: 12px;
  font-weight: 500;
  cursor: pointer;
  transition:
    background-color 0.14s ease,
    border-color 0.14s ease;
}
.workbench-row-action:hover {
  background: var(--bg-soft);
  border-color: var(--border-base);
}
@media (max-width: 768px) {
  .workbench-section-header {
    padding: 10px 14px;
  }
  .workbench-task {
    gap: 10px;
    min-height: 60px;
    padding: 10px 14px;
  }
  .workbench-row-action {
    min-height: 38px;
    padding: 0 11px;
  }
}
</style>
