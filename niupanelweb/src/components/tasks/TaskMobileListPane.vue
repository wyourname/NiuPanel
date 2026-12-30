<template>
  <div class="task-mobile-desk flex-1 flex flex-col overflow-hidden relative">
    <h1 class="sr-only">任务</h1>
    <div class="flex flex-col shrink-0 bg-card border-b border-light z-20 pt-2">
      <div class="flex h-12 items-center justify-between gap-2 px-3">
        <label
          class="flex h-11 min-w-0 flex-1 items-center rounded-md border border-light bg-base px-2.5 transition-colors focus-within:border-primary/50 focus-within:bg-card"
        >
          <span class="i-ep-search mr-2 shrink-0 text-xs text-muted"></span>
          <input
            v-model="searchValue"
            type="search"
            inputmode="search"
            aria-label="搜索任务名称或脚本"
            placeholder="搜索任务名称或脚本"
            class="task-mobile-search-input min-w-0 flex-1 appearance-none border-none bg-transparent text-xs text-default outline-none"
          />
          <span
            v-if="loading && totalTasks > 0"
            class="i-ep-loading ml-2 shrink-0 animate-spin text-primary"
          ></span>
        </label>

        <button
          v-if="!selectionMode"
          type="button"
          class="accent-subtle h-11 w-11 shrink-0 rounded-md flex-center transition-[filter,box-shadow] duration-200 hover:brightness-95 focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-primary/25"
          title="新建任务"
          aria-label="新建任务"
          @click="emit('create')"
        >
          <span class="i-ep-plus text-[17px]"></span>
        </button>
        <el-dropdown
          v-if="!selectionMode"
          trigger="click"
          @command="handleSecondaryCommand"
        >
          <button
            type="button"
            class="h-11 w-11 shrink-0 rounded-md text-secondary flex-center hover:bg-soft"
            aria-label="任务操作"
          >
            <span class="i-ep-more-filled"></span>
          </button>
          <template #dropdown>
            <el-dropdown-menu class="modern-dropdown">
              <el-dropdown-item command="import">
                <span class="i-ep-link mr-2 text-secondary" aria-hidden="true"></span>从 URL 导入
              </el-dropdown-item>
              <el-dropdown-item command="select">
                <span class="i-ep-finished mr-2 text-secondary" aria-hidden="true"></span>批量选择
              </el-dropdown-item>
            </el-dropdown-menu>
          </template>
        </el-dropdown>
        <button
          v-else
          type="button"
          class="h-11 shrink-0 px-2 text-sm text-primary"
          @click="emit('cancel-selection')"
        >
          取消
        </button>
      </div>
      <div
        class="flex items-center gap-1 overflow-x-auto no-scrollbar w-full px-3 pb-2"
      >
        <button
          v-for="item in statusPills"
          :key="item.value"
          class="h-11 shrink-0 px-2.5 rounded-md text-[12px] font-semibold transition-colors border-none outline-none"
          :class="
            statusValue === item.value
              ? 'accent-subtle'
              : 'text-muted hover:bg-soft hover:text-secondary'
          "
          @click="statusValue = item.value"
        >
          {{ item.label }}
        </button>
      </div>
    </div>

    <div
      v-if="selectionMode"
      class="task-mobile-selection-banner flex min-h-11 shrink-0 items-center justify-between gap-2 border-b border-[var(--accent-subtle-border)] bg-[var(--accent-subtle-bg)] px-3"
    >
      <span
        class="text-xs font-semibold tabular-nums text-[var(--accent-subtle-text)]"
      >
        {{ selectedIds.length ? `已选 ${selectedIds.length} 项` : "点击任务以多选" }}
      </span>
      <button
        type="button"
        class="min-h-11 rounded-md px-2 text-xs font-semibold text-primary disabled:opacity-45"
        :disabled="!tasks.length"
        @click="emit('select-all')"
      >
        {{ isAllSelected ? "取消全选" : "全选" }}
      </button>
    </div>

    <TaskSavedViews v-model:query="searchValue" v-model:status="statusValue" />

    <div class="flex-1 relative flex flex-col min-h-0">
      <div v-if="loading && totalTasks === 0" class="h-full p-4">
        <el-skeleton animated :loading="true" :count="6" />
      </div>
      <div v-else class="h-full">
        <PullToRefresh :on-refresh="refreshTasks" :disabled="false">
          <TaskCardList
            :filtered="Boolean(searchValue || statusValue !== 'all')"
            @create="emit('create')"
            @clear-filter="
              searchValue = '';
              statusValue = 'all';
            "
            :tasks="tasks"
            :selected-tasks="selectedTasks"
            :selection-mode="selectionMode"
            :loading="loading"
            :no-more="noMore"
            @load-more="emit('load-more')"
            @selection-change="
              (task, selected) => emit('selection-change', task, selected)
            "
            @run="emit('run', $event)"
            @stop="emit('stop', $event)"
            @pause="emit('pause', $event)"
            @resume="emit('resume', $event)"
            @enable="emit('enable', $event)"
            @disable="emit('disable', $event)"
            @delete="emit('delete', $event)"
            @pin="emit('pin', $event)"
            @unpin="emit('unpin', $event)"
            @edit="emit('edit', $event)"
            @share="emit('share', $event)"
            @logs="emit('logs', $event)"
            @toggle-enable="
              (task, enabled) => emit('toggle-enable', task, enabled)
            "
            @edit-variables="emit('edit-variables', $event)"
            @more-actions="emit('more-actions', $event)"
            @enter-selection="emit('enter-selection', $event)"
            @edit-cron="emit('edit-cron', $event)"
          />
        </PullToRefresh>
      </div>
    </div>

    <MobileSelectionBar
      :count="selectedIds.length"
      :actions="mobileActions"
      :is-all-selected="isAllSelected"
      @cancel="emit('cancel-selection')"
      @select-all="emit('select-all')"
      @command="handleSelectionCommand"
    >
      <template #more>
        <el-dropdown-item command="resume">
          <div class="flex items-center gap-2">
            <div class="i-ep-refresh text-secondary"></div>
            恢复运行
          </div>
        </el-dropdown-item>
        <el-dropdown-item command="share">
          <div class="flex items-center gap-2">
            <div class="i-ep-share text-secondary"></div>
            分享选中
          </div>
        </el-dropdown-item>
        <el-dropdown-item command="pin">
          <div class="flex items-center gap-2">
            <div class="i-ep-top text-secondary"></div>
            批量置顶
          </div>
        </el-dropdown-item>
        <el-dropdown-item command="unpin">
          <div class="flex items-center gap-2">
            <div class="i-ep-bottom text-secondary"></div>
            取消置顶
          </div>
        </el-dropdown-item>
        <el-dropdown-item command="enable" divided>
          <div class="flex items-center gap-2">
            <div class="i-ep-check text-secondary"></div>
            批量启用
          </div>
        </el-dropdown-item>
        <el-dropdown-item command="disable">
          <div class="flex items-center gap-2 text-rose-500">
            <div class="i-ep-close"></div>
            批量禁用
          </div>
        </el-dropdown-item>
      </template>
    </MobileSelectionBar>
  </div>
</template>

<script setup lang="ts">
import TaskSavedViews from "./TaskSavedViews.vue";
import { computed } from "vue";
import type { Task } from "@/types";
import {
  isTaskBulkCommand,
  type TaskBulkCommand,
} from "../../composables/taskPageTypes";
import { statusPills } from "../../composables/useTaskPresentation";
import MobileSelectionBar from "../common/MobileSelectionBar.vue";
import PullToRefresh from "../common/PullToRefresh.vue";
import TaskCardList from "./TaskCardList.vue";

const props = defineProps<{
  isAllSelected: boolean;
  loading: boolean;
  noMore: boolean;
  refreshTasks: () => unknown;
  searchQuery: string;
  selectedIds: number[];
  selectedTasks: Task[];
  selectionMode: boolean;
  statusFilter: string;
  tasks: Task[];
  totalTasks: number;
}>();

const emit = defineEmits<{
  (event: "bulk-command", command: TaskBulkCommand): void;
  (event: "bulk-delete"): void;
  (event: "bulk-pause"): void;
  (event: "bulk-run"): void;
  (event: "bulk-stop"): void;
  (event: "cancel-selection"): void;

  (event: "delete", id: number): void;
  (event: "disable", id: number): void;
  (event: "edit", task: Task): void;
  (event: "edit-cron", task: Task): void;
  (event: "edit-variables", taskId: number): void;
  (event: "enable", id: number): void;
  (event: "enter-selection", task: Task): void;
  (event: "load-more"): void;
  (event: "logs", task: Task): void;
  (event: "more-actions", task: Task): void;
  (event: "create"): void;
  (event: "quick-create"): void;
  (event: "start-selection"): void;
  (event: "pause", id: number): void;
  (event: "pin", id: number): void;
  (event: "resume", id: number): void;
  (event: "run", id: number): void;
  (event: "select-all"): void;
  (event: "selection-change", task: Task, selected: boolean): void;
  (event: "share", task: Task): void;
  (event: "stop", id: number): void;
  (event: "toggle-enable", task: Task, enabled: boolean): void;
  (event: "unpin", id: number): void;
  (event: "update:searchQuery", value: string): void;
  (event: "update:statusFilter", value: string): void;
}>();

const handleBulkCommand = (command: unknown) => {
  if (isTaskBulkCommand(command)) {
    emit("bulk-command", command);
  }
};

const handleSecondaryCommand = (command: string) => {
  if (command === "import") emit("quick-create");
  else emit("start-selection");
};

const searchValue = computed({
  get: () => props.searchQuery,
  set: (value: string) => emit("update:searchQuery", value),
});

const statusValue = computed({
  get: () => props.statusFilter,
  set: (value: string) => emit("update:statusFilter", value),
});

const mobileActions = [
  { command: "run", label: "运行", icon: "i-ep-video-play" },
  { command: "pause", label: "暂停", icon: "i-ep-video-pause" },
  { command: "stop", label: "停止", icon: "i-ep-switch-button" },
  { command: "delete", label: "删除", icon: "i-ep-delete", danger: true },
];
const handleSelectionCommand = (command: string) => {
  if (command === "run") emit("bulk-run");
  else if (command === "pause") emit("bulk-pause");
  else if (command === "stop") emit("bulk-stop");
  else if (command === "delete") emit("bulk-delete");
  else handleBulkCommand(command);
};
</script>

<style scoped>
.task-mobile-search-input::placeholder {
  color: var(--text-muted);
  opacity: 0.7;
}
</style>
