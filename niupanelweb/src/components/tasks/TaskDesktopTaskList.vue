<template>
  <div class="task-navigator-panel flex flex-1 flex-col min-h-0">
    <slot name="bulk-toolbar" />
    <div
      class="task-navigator-list flex-1 overflow-y-auto custom-scrollbar"
      :class="{ 'is-selecting': selectionMode }"
      @scroll.passive="handleScroll"
    >
      <div v-if="loading && totalTasks === 0" class="p-3 space-y-2">
        <el-skeleton animated :loading="true" :count="6">
          <template #template>
            <div class="flex items-center gap-3 p-2.5 bg-white/5 rounded-md">
              <el-skeleton-item
                variant="circle"
                style="width: 40px; height: 40px"
              />
              <div class="flex-1 space-y-2">
                <el-skeleton-item variant="text" style="width: 40%" />
                <el-skeleton-item variant="text" style="width: 70%" />
              </div>
            </div>
          </template>
        </el-skeleton>
      </div>

      <div v-else class="task-register">
        <div
          v-if="tasks.length"
          class="task-register-columns"
          aria-hidden="true"
        >
          <div class="task-col-identity">
            <button
              v-if="selectionMode"
              type="button"
              class="task-check-btn"
              aria-label="全选任务"
              :aria-pressed="isAllSelected"
              @click="emit('select-all')"
            >
              <span
                class="task-checkbox"
                :class="{
                  'is-checked': isAllSelected,
                  'is-indeterminate': isSomeSelected,
                }"
              >
                <span v-if="isAllSelected" class="i-ep-check text-[10px]" />
                <span
                  v-else-if="isSomeSelected"
                  class="i-ep-minus text-[10px]"
                />
              </span>
            </button>
            <span>任务 / 脚本</span>
          </div>
          <span>运行状态</span>
          <span class="task-schedule-column">执行计划</span>
          <span class="task-next-column">下次运行</span>
          <span v-if="!selectionMode" class="task-action-column">操作</span>
        </div>
      <div
        v-if="tasks.length === 0"
        class="flex-center flex-col px-6 py-20 text-center text-muted"
      >
        <div class="h-11 w-11 rounded-md bg-soft flex-center mb-3">
          <div class="i-ep-search text-[20px]"></div>
        </div>
        <span class="text-sm font-semibold text-default">{{
          filtered ? "没有匹配的任务" : "还没有任务"
        }}</span>
        <button
          type="button"
          class="mt-3 min-h-11 rounded-md px-4 text-sm text-primary hover:bg-soft"
          @click="filtered ? emit('clear-filter') : emit('create')"
        >
          {{ filtered ? "清除筛选" : "新建任务" }}
        </button>
      </div>

      <el-dropdown
        v-for="task in tasks"
        :key="task.id"
        trigger="contextmenu"
        placement="bottom-end"
        @command="(command: unknown) => handleContextCommand(command, task)"
        class="block w-full"
      >
        <TaskDeskRow
          class="task-navigator-item"
          :task="task"
          :selected="isTaskSelected(task)"
          :selection-mode="selectionMode"
          @select="emit('selection-change', task, $event)"
          @open="
            selectionMode
              ? emit('selection-change', task, !isTaskSelected(task))
              : emit('select-task', task)
          "
          @run="emit('run', $event)"
          @command="handleContextCommand($event, task)"
        />
        <template #dropdown>
          <el-dropdown-menu class="modern-dropdown w-44">
            <el-dropdown-item v-if="task.status === 'Running'" command="stop">
              <span class="i-ep-switch-button mr-2 text-secondary" aria-hidden="true"></span>停止执行
            </el-dropdown-item>
            <el-dropdown-item command="edit">
              <span class="i-ep-setting mr-2 text-secondary" aria-hidden="true"></span>任务设置
            </el-dropdown-item>
            <el-dropdown-item command="script">
              <span class="i-ep-edit-pen mr-2 text-secondary" aria-hidden="true"></span>编辑脚本
            </el-dropdown-item>
            <el-dropdown-item command="vars">
              <span class="i-ep-key mr-2 text-secondary" aria-hidden="true"></span>环境变量
            </el-dropdown-item>
            <el-dropdown-item :command="task.enabled ? 'disable' : 'enable'">
              <span
                :class="task.enabled ? 'i-ep-turn-off' : 'i-ep-open'"
                class="mr-2 text-secondary"
                aria-hidden="true"
              ></span>{{ task.enabled ? "禁用任务" : "启用任务" }}
            </el-dropdown-item>
            <el-dropdown-item command="pin" divided>
              <span
                :class="task.is_pinned ? 'i-ep-bottom' : 'i-ep-top'"
                class="mr-2 text-secondary"
                aria-hidden="true"
              ></span>{{ task.is_pinned ? "取消置顶" : "置顶任务" }}
            </el-dropdown-item>
            <el-dropdown-item command="share">
              <span class="i-ep-share mr-2 text-secondary" aria-hidden="true"></span>分享任务
            </el-dropdown-item>
            <el-dropdown-item command="delete" divided class="!text-rose-500">
              <span class="i-ep-delete mr-2" aria-hidden="true"></span>删除任务
            </el-dropdown-item>
          </el-dropdown-menu>
        </template>
      </el-dropdown>

      <div v-if="loading && totalTasks > 0" class="py-3 text-center">
        <div class="i-ep-loading animate-spin text-primary inline-block"></div>
      </div>
    </div>
    </div>
  </div>
</template>

<script setup lang="ts">
import { computed } from "vue";
import type { Task } from "@/types";
import {
  isTaskContextCommand,
  type TaskContextCommand,
} from "../../composables/taskPageTypes";
import TaskDeskRow from "./TaskDeskRow.vue";

const props = defineProps<{
  expanded: boolean;
  loading: boolean;
  noMore: boolean;
  selectedIds: number[];
  selectedTaskId: number | null;
  selectionMode: boolean;
  tasks: Task[];
  filtered: boolean;
  totalTasks: number;
}>();

const emit = defineEmits<{
  (event: "create"): void;
  (event: "clear-filter"): void;
  (event: "context-command", command: TaskContextCommand, task: Task): void;
  (event: "delete", id: number): void;
  (event: "load-more"): void;
  (event: "more-actions", task: Task): void;
  (event: "run", id: number): void;
  (event: "select-all"): void;
  (event: "select-task", task: Task): void;
  (event: "selection-change", task: Task, value: boolean): void;
  (event: "stop", id: number): void;
  (event: "toggle-enable", task: Task, enabled: boolean): void;
}>();

const handleContextCommand = (command: unknown, task: Task) => {
  if (isTaskContextCommand(command)) {
    emit("context-command", command, task);
  }
};

const handleScroll = (event: Event) => {
  if (props.loading || props.noMore) return;

  const target = event.currentTarget as HTMLElement;
  const remaining =
    target.scrollHeight - target.scrollTop - target.clientHeight;
  if (remaining <= 20) emit("load-more");
};

const isTaskSelected = (task: Task) => {
  return props.selectionMode
    ? props.selectedIds.includes(task.id)
    : props.selectedTaskId === task.id;
};

const isAllSelected = computed(
  () =>
    props.tasks.length > 0 && props.selectedIds.length === props.tasks.length,
);
const isSomeSelected = computed(
  () =>
    props.selectedIds.length > 0 &&
    props.selectedIds.length < props.tasks.length,
);
</script>

<style scoped>
.task-navigator-panel {
  border: 1px solid var(--border-light);
  border-radius: 12px;
  background: var(--bg-card);
  box-shadow: var(--shadow-surface);
  overflow: hidden;
}
.task-navigator-list {
  --task-columns: minmax(220px, 1.35fr) minmax(90px, 0.55fr)
    minmax(125px, 0.85fr) minmax(135px, 0.85fr) 268px;
  min-height: 0;
  padding: 0;
}
.task-navigator-list.is-selecting {
  --task-columns: minmax(260px, 1.8fr) minmax(100px, 0.6fr)
    minmax(140px, 0.9fr) minmax(145px, 0.9fr);
}
.task-register-columns {
  display: grid;
  grid-template-columns: var(--task-columns);
  gap: 16px;
  align-items: center;
  position: sticky;
  top: 0;
  z-index: 2;
  min-height: 36px;
  background: var(--bg-subtle);
  padding: 0 16px;
  border-bottom: 1px solid var(--border-light);
  color: var(--text-muted);
  font-size: 12px;
  font-weight: 500;
}
.task-col-identity {
  display: flex;
  align-items: center;
  gap: 10px;
  min-width: 0;
}
.task-check-btn {
  display: inline-flex;
  align-items: center;
  justify-content: center;
  width: 28px;
  height: 28px;
  margin-left: -4px;
  padding: 0;
  border: 0;
  border-radius: 6px;
  background: transparent;
  cursor: pointer;
  flex-shrink: 0;
}
.task-check-btn:hover .task-checkbox {
  border-color: var(--brand-primary);
}
.task-check-btn:focus-visible {
  outline: 2px solid var(--brand-primary);
  outline-offset: 1px;
}
.task-checkbox {
  display: inline-flex;
  align-items: center;
  justify-content: center;
  width: 16px;
  height: 16px;
  border: 1.5px solid var(--border-base);
  border-radius: 4px;
  background: var(--bg-card);
  color: var(--button-primary-text);
  transition:
    background-color 0.14s ease,
    border-color 0.14s ease;
}
.task-checkbox.is-checked,
.task-checkbox.is-indeterminate {
  border-color: var(--button-primary-bg);
  background: var(--button-primary-bg);
}
.task-action-column {
  text-align: right;
  padding-right: 6px;
}
@container (max-width:1100px) {
  .task-navigator-list {
    --task-columns: minmax(180px, 1.5fr) 92px minmax(110px, 0.9fr) 268px;
  }
  .task-navigator-list.is-selecting {
    --task-columns: minmax(220px, 1.7fr) 100px minmax(120px, 0.9fr);
  }
  .task-next-column {
    display: none;
  }
}
@container (max-width:850px) {
  .task-navigator-list {
    --task-columns: minmax(0, 1fr) 92px 268px;
  }
  .task-navigator-list.is-selecting {
    --task-columns: minmax(0, 1fr) 100px;
  }
  .task-schedule-column {
    display: none;
  }
}
@container (max-width:700px) {
  .task-navigator-list {
    --task-columns: minmax(0, 1fr) 82px;
  }
  .task-navigator-list.is-selecting {
    --task-columns: minmax(0, 1fr) 86px;
  }
  .task-register-columns {
    display: none;
  }
}
</style>
