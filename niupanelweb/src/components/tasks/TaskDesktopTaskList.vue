<template>
  <div
    class="task-navigator-list flex-1 overflow-y-auto custom-scrollbar"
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

    <div
      v-else
      class="task-register"
      :class="{ 'is-selecting': selectionMode }"
    >
      <div v-if="tasks.length" class="task-register-columns" aria-hidden="true">
        <span>任务 / 脚本</span><span>运行状态</span
        ><span class="task-schedule-column">执行计划</span
        ><span class="task-next-column">下次运行</span
        ><span class="task-action-column">操作</span>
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
          <el-dropdown-menu class="modern-dropdown w-48">
            <el-dropdown-item command="new_log_window"
              >新开日志窗口</el-dropdown-item
            >
            <el-dropdown-item command="stop" v-if="task.status === 'Running'">
              <div class="flex items-center gap-3">
                <div class="i-ep-video-pause text-lg text-rose-500"></div>
                停止执行
              </div>
            </el-dropdown-item>
            <el-dropdown-item command="edit">
              <div class="flex items-center gap-3">
                <div class="i-ep-edit text-lg"></div>
                编辑任务
              </div>
            </el-dropdown-item>
            <el-dropdown-item command="script">
              <div class="flex items-center gap-3">
                <div class="i-ep-document text-lg text-purple-500"></div>
                编辑代码
              </div>
            </el-dropdown-item>
            <el-dropdown-item command="vars">
              <div class="flex items-center gap-3">
                <div class="i-ep-key text-lg text-emerald-500"></div>
                环境变量
              </div>
            </el-dropdown-item>
            <el-dropdown-item command="cron">
              <div class="flex items-center gap-3">
                <div class="i-ep-clock text-lg text-orange-400"></div>
                定时规则
              </div>
            </el-dropdown-item>
            <el-dropdown-item :command="task.enabled ? 'disable' : 'enable'">
              <div class="flex items-center gap-3">
                <div
                  class="text-lg"
                  :class="
                    task.enabled
                      ? 'i-ep-turn-off text-amber-500'
                      : 'i-ep-open text-emerald-500'
                  "
                ></div>
                {{ task.enabled ? "禁用任务" : "启用任务" }}
              </div>
            </el-dropdown-item>
            <el-dropdown-item command="share">
              <div class="flex items-center gap-3">
                <div class="i-ep-share text-lg text-purple-500"></div>
                分享任务
              </div>
            </el-dropdown-item>
            <div class="h-px bg-light/50 my-1 mx-2"></div>
            <el-dropdown-item command="pin">
              <div class="flex items-center gap-3">
                <div class="i-ep-top text-lg text-blue-500"></div>
                {{ task.is_pinned ? "取消置顶" : "置顶任务" }}
              </div>
            </el-dropdown-item>
            <el-dropdown-item command="delete">
              <div class="flex items-center gap-3">
                <div class="i-ep-delete text-lg text-rose-500"></div>
                删除任务
              </div>
            </el-dropdown-item>
            <div class="h-px bg-light/50 my-1 mx-2"></div>
            <el-dropdown-item command="select">
              <div class="flex items-center gap-3">
                <div class="i-ep-finished text-lg text-primary"></div>
                多选该任务
              </div>
            </el-dropdown-item>
          </el-dropdown-menu>
        </template>
      </el-dropdown>

      <div v-if="loading && totalTasks > 0" class="py-3 text-center">
        <div class="i-ep-loading animate-spin text-primary inline-block"></div>
      </div>
    </div>
  </div>
</template>

<script setup lang="ts">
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
</script>

<style scoped>
.task-navigator-list {
  --task-columns: minmax(220px, 1.35fr) minmax(90px, 0.55fr)
    minmax(125px, 0.85fr) minmax(135px, 0.85fr) 268px;
  min-height: 0;
  padding: 0;
  border: 1px solid var(--border-light);
  border-radius: 12px;
  background: var(--bg-card);
  box-shadow: var(--shadow-surface);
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
.task-action-column {
  text-align: right;
  padding-right: 6px;
}
.is-selecting {
  padding-left: 22px;
}
@container (max-width:1100px) {
  .task-navigator-list {
    --task-columns: minmax(180px, 1.5fr) 92px minmax(110px, 0.9fr) 268px;
  }
  .task-next-column {
    display: none;
  }
}
@container (max-width:850px) {
  .task-navigator-list {
    --task-columns: minmax(0, 1fr) 92px 268px;
  }
  .task-schedule-column {
    display: none;
  }
}
@container (max-width:700px) {
  .task-navigator-list {
    --task-columns: minmax(0, 1fr) 82px;
  }
  .task-register-columns {
    display: none;
  }
}
</style>
