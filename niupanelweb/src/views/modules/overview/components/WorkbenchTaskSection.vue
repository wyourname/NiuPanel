<template>
  <section class="workbench-section">
    <div class="workbench-section-header">
      <h2>{{ title }}</h2>
      <RouterLink :to="{ name: 'tasks', query: { status } }"
        >查看全部<span class="i-ep-arrow-right"></span
      ></RouterLink>
    </div>
    <div v-if="loading" class="p-5"><el-skeleton :rows="2" animated /></div>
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
          <span class="block truncate font-semibold">{{ task.name }}</span>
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
  border-radius: 12px;
  background: var(--bg-card);
  box-shadow: var(--shadow-surface);
  overflow: hidden;
}
.workbench-section-header {
  display: flex;
  justify-content: space-between;
  align-items: center;
  padding: 11px 16px;
  gap: 12px;
  border-bottom: 1px solid var(--border-light);
  background: var(--bg-subtle);
}
.workbench-section-header h2 {
  margin: 0;
  font-size: 14px;
  font-weight: 600;
}
.workbench-section-header a {
  display: inline-flex;
  align-items: center;
  gap: 4px;
  font-size: 12px;
  color: var(--el-color-primary);
  text-decoration: none;
  min-height: 32px;
}
.workbench-empty {
  margin: 0;
  padding: 24px 16px;
  color: var(--text-secondary);
  font-size: 13px;
}
.workbench-task {
  display: flex;
  align-items: center;
  gap: 12px;
  min-height: 68px;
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
  line-height: 1.7;
}
.workbench-task a:hover {
  color: var(--el-color-primary);
}
.workbench-row-action {
  display: flex;
  align-items: center;
  gap: 6px;
  min-height: 44px;
  padding: 8px;
  color: var(--el-color-primary);
  font-size: 12px;
  border-radius: 6px;
}
.workbench-row-action:hover {
  background: var(--bg-soft);
}
</style>
