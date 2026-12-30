<template>
  <aside
    ref="pane"
    class="task-navigator relative flex shrink-0 flex-col z-20"
    :class="{ 'is-expanded': expanded }"
    :style="{ width: expanded ? '100%' : `min(${width}px, 42%)` }"
  >
    <TaskDesktopNavigatorHeader
      v-model:search-query="searchValue"
      v-model:selection-mode="selectionModeValue"
      :is-all-selected="isAllSelected"
      :selected-count="selectedIds.length"
      @cancel-selection="emit('cancel-selection')"
      @create="emit('create')"
      @select-all="emit('select-all')"
    >
      <template #filters>
        <TaskDesktopStatusFilterBar v-model:status-filter="statusValue" />
      </template>
    </TaskDesktopNavigatorHeader>

    <TaskSavedViews v-model:query="searchValue" v-model:status="statusValue" />

    <TaskDesktopTaskList
      :expanded="expanded"
      :filtered="Boolean(searchValue || statusValue !== 'all')"
      @create="emit('create')"
      @clear-filter="
        searchValue = '';
        statusValue = 'all';
      "
      :loading="loading"
      :no-more="noMore"
      :selected-ids="selectedIds"
      :selected-task-id="selectedTaskId"
      :selection-mode="selectionMode"
      :tasks="tasks"
      :total-tasks="totalTasks"
      @context-command="
        (command, task) => emit('context-command', command, task)
      "
      @delete="emit('delete', $event)"
      @load-more="emit('load-more')"
      @more-actions="emit('more-actions', $event)"
      @run="emit('run', $event)"
      @select-all="emit('select-all')"
      @select-task="emit('select-task', $event)"
      @selection-change="
        (task, selected) => emit('selection-change', task, selected)
      "
      @stop="emit('stop', $event)"
      @toggle-enable="(task, enabled) => emit('toggle-enable', task, enabled)"
    >
      <template #bulk-toolbar>
        <transition name="el-fade-in-linear">
          <TaskDesktopBulkToolbar
            v-if="selectionMode"
            :is-all-selected="isAllSelected"
            :selected-count="selectedIds.length"
            :total-count="tasks.length"
            @bulk-disable="emit('bulk-disable')"
            @bulk-enable="emit('bulk-enable')"
            @bulk-more-command="emit('bulk-more-command', $event)"
            @bulk-pause="emit('bulk-pause')"
            @bulk-pin="emit('bulk-pin')"
            @bulk-run="emit('bulk-run')"
            @bulk-share="emit('bulk-share')"
            @bulk-stop="emit('bulk-stop')"
            @cancel-selection="emit('cancel-selection')"
            @select-all="emit('select-all')"
          />
        </transition>
      </template>
    </TaskDesktopTaskList>
    <div
      v-if="!expanded"
      class="task-pane-resizer"
      role="separator"
      tabindex="0"
      aria-label="任务列表宽度"
      aria-orientation="vertical"
      :aria-valuenow="width"
      aria-valuemin="280"
      @pointerdown="startResize"
      @keydown.left.prevent="resize(width - 20)"
      @keydown.right.prevent="resize(width + 20)"
    ></div>
  </aside>
</template>

<script setup lang="ts">
import TaskSavedViews from "./TaskSavedViews.vue";
import { useTaskPaneWidth } from "@/composables/useTaskPaneWidth";
import { computed, ref } from "vue";
import type { Task } from "@/types";
import type {
  TaskBulkMoreCommand,
  TaskContextCommand,
} from "../../composables/taskPageTypes";
import TaskDesktopBulkToolbar from "./TaskDesktopBulkToolbar.vue";
import TaskDesktopNavigatorHeader from "./TaskDesktopNavigatorHeader.vue";
import TaskDesktopStatusFilterBar from "./TaskDesktopStatusFilterBar.vue";
import TaskDesktopTaskList from "./TaskDesktopTaskList.vue";

const pane = ref<HTMLElement | null>(null);
const { width, resize, startResize } = useTaskPaneWidth(pane);

const props = defineProps<{
  expanded: boolean;
  loading: boolean;
  noMore: boolean;
  searchQuery: string;
  selectedIds: number[];
  selectedTaskId: number | null;
  selectionMode: boolean;
  statusFilter: string;
  tasks: Task[];
  totalTasks: number;
}>();

const emit = defineEmits<{
  (event: "bulk-disable"): void;
  (event: "bulk-enable"): void;
  (event: "bulk-more-command", command: TaskBulkMoreCommand): void;
  (event: "bulk-pause"): void;
  (event: "bulk-pin"): void;
  (event: "bulk-run"): void;
  (event: "bulk-share"): void;
  (event: "bulk-stop"): void;
  (event: "cancel-selection"): void;
  (event: "context-command", command: TaskContextCommand, task: Task): void;
  (event: "create"): void;
  (event: "delete", id: number): void;
  (event: "load-more"): void;
  (event: "more-actions", task: Task): void;
  (event: "quick-create"): void;
  (event: "run", id: number): void;
  (event: "select-all"): void;
  (event: "select-task", task: Task): void;
  (event: "selection-change", task: Task, value: boolean): void;
  (event: "stop", id: number): void;
  (event: "toggle-enable", task: Task, enabled: boolean): void;
  (event: "update:searchQuery", value: string): void;
  (event: "update:selectionMode", value: boolean): void;
  (event: "update:statusFilter", value: string): void;
}>();

const isAllSelected = computed(
  () =>
    props.selectedIds.length === props.tasks.length && props.tasks.length > 0,
);

const searchValue = computed({
  get: () => props.searchQuery,
  set: (value: string) => emit("update:searchQuery", value),
});

const statusValue = computed({
  get: () => props.statusFilter,
  set: (value: string) => emit("update:statusFilter", value),
});

const selectionModeValue = computed({
  get: () => props.selectionMode,
  set: (value: boolean) => emit("update:selectionMode", value),
});
</script>

<style scoped>
.task-navigator {
  min-width: 280px;
  min-height: 0;
  background: transparent;
  container-type: inline-size;
}
.task-navigator.is-expanded {
  padding: 0 12px;
  max-width: 1440px;
  margin-inline: auto;
}
@media (max-width: 1100px) {
  .task-navigator.is-expanded {
    padding: 0 8px;
  }
}

.task-pane-resizer {
  position: absolute;
  top: 0;
  right: -3px;
  bottom: 0;
  width: 6px;
  cursor: col-resize;
  z-index: 30;
  touch-action: none;
}
.task-pane-resizer:hover,
.task-pane-resizer:focus-visible {
  background: var(--accent-subtle-border);
  outline: none;
}
</style>
