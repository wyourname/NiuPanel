<template>
  <section
    v-if="!loading && !totalTasks && !searchQuery && statusFilter === 'all'"
    class="task-first-run"
  >
    <div class="task-first-copy">
      <h1>任务</h1>
      <div class="task-first-message">
        <h2>把重复的事，<br />交给脚本。</h2>
        <p>
          从一个脚本或一条命令开始。<br />按需定时，随时查看每次运行的结果。
        </p>
        <div class="task-first-actions">
          <el-button type="primary" @click="emit('create')"
            ><span class="i-ep-plus mr-2"></span>创建第一个任务</el-button
          ><el-button text @click="emit('quick-create')"
            >从 URL 导入<span class="i-ep-top-right ml-2"></span
          ></el-button>
        </div>
      </div>
    </div>
    <div class="task-first-guide">
      <h2>一个任务，三个步骤</h2>
      <div>
        <span class="i-carbon-terminal"></span>
        <section>
          <h3>放入脚本</h3>
          <p>上传文件、粘贴 URL，或直接输入命令。</p>
        </section>
      </div>
      <div>
        <span class="i-ep-clock"></span>
        <section>
          <h3>安排时间</h3>
          <p>手动执行或设定定时，按你的节奏来。</p>
        </section>
      </div>
      <div>
        <span class="i-ep-document"></span>
        <section>
          <h3>查看结果</h3>
          <p>日志、历史和脚本，在任务里就能找到。</p>
        </section>
      </div>
    </div>
  </section>
  <section v-else class="task-desk">
    <TaskDesktopNavigator
      :expanded="true"
      v-model:search-query="searchQueryValue"
      v-model:selection-mode="selectionModeValue"
      v-model:status-filter="statusFilterValue"
      :loading="loading"
      :no-more="noMore"
      :selected-ids="selectedIds"
      :selected-task-id="selectedTaskId"
      :tasks="tasks"
      :total-tasks="totalTasks"
      @bulk-disable="emit('bulk-disable')"
      @bulk-enable="emit('bulk-enable')"
      @bulk-more-command="emit('bulk-more-command', $event)"
      @bulk-pause="emit('bulk-pause')"
      @bulk-pin="emit('bulk-pin')"
      @bulk-run="emit('bulk-run')"
      @bulk-share="emit('bulk-share')"
      @bulk-stop="emit('bulk-stop')"
      @cancel-selection="emit('cancel-selection')"
      @context-command="
        (command, task) => emit('context-command', command, task)
      "
      @create="emit('create')"
      @delete="emit('delete', $event)"
      @load-more="emit('load-more')"
      @more-actions="emit('more-actions', $event)"
      @quick-create="emit('quick-create')"
      @run="emit('run', $event)"
      @select-all="emit('select-all')"
      @select-task="emit('select-task', $event)"
      @selection-change="
        (task, selected) => emit('selection-change', task, selected)
      "
      @stop="emit('stop', $event)"
      @toggle-enable="(task, enabled) => emit('toggle-enable', task, enabled)"
    />
  </section>
</template>

<script setup lang="ts">
import { computed, ref } from "vue";
import type { Task } from "@/types";
import type {
  TaskBulkMoreCommand,
  TaskContextCommand,
  TaskDetailMoreCommand,
  TaskDetailTab,
  TaskEditorOptions,
  TaskFocusableRef,
  TaskFooterAction,
  TaskLogFetcher,
  TaskLogUiEvent,
  TaskLogViewerRef,
  TaskRunTimelineItem,
  TaskScriptEditorRef,
} from "../../composables/taskPageTypes";
import TaskDesktopNavigator from "./TaskDesktopNavigator.vue";

type TaskDesktopLayoutExpose = TaskLogViewerRef & TaskFocusableRef;

const props = defineProps<{
  activeTab: TaskDetailTab;
  loading: boolean;
  logProgressValue: number;
  logQrCodeData: string | null;
  logSearchQuery: string;
  noMore: boolean;
  runs: TaskRunTimelineItem[];
  scriptContent: string;
  scriptEditorOptions: TaskEditorOptions;
  scriptLanguage: string;
  scriptLoading: boolean;
  scriptSaving: boolean;
  searchQuery: string;
  selectedIds: number[];
  selectedRunId: number | null;
  selectedTaskId: number | null;
  selectionMode: boolean;
  showLogProgress: boolean;
  showSearch: boolean;
  statusFilter: string;
  task?: Task;
  tasks: Task[];
  timelineHasMore: boolean;
  timelineLoading: boolean;
  timelinePage: number;
  totalTasks: number;
}>();

const emit = defineEmits<{
  (event: "action", action: TaskFooterAction): void;
  (event: "back"): void;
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
  (event: "detail-command", command: TaskDetailMoreCommand): void;
  (event: "edit", task: Task): void;
  (event: "expand-qr"): void;
  (event: "load-more"): void;
  (event: "load-more-timeline"): void;
  (event: "more-actions", task: Task): void;
  (event: "quick-create"): void;
  (event: "refresh-timeline"): void;
  (event: "run", id: number): void;
  (event: "save-script"): void;
  (event: "script-editor-mount", editor: TaskScriptEditorRef): void;
  (event: "select-all"): void;
  (event: "select-task", task: Task): void;
  (event: "select-timeline", runId: number | null): void;
  (event: "selection-change", task: Task, value: boolean): void;
  (event: "stop", id: number): void;
  (event: "toggle-enable", task: Task, enabled: boolean): void;
  (event: "toggle-search"): void;
  (event: "ui-event", payload: TaskLogUiEvent): void;
  (event: "update:activeTab", tab: TaskDetailTab): void;
  (event: "update:logSearchQuery", query: string): void;
  (event: "update:scriptContent", content: string): void;
  (event: "update:searchQuery", value: string): void;
  (event: "update:selectionMode", value: boolean): void;
  (event: "update:showSearch", visible: boolean): void;
  (event: "update:statusFilter", value: string): void;
  (event: "variables-saved"): void;
  (event: "view-log", logPath: string, runId: number): void;
}>();

const model = <T,>(get: () => T, update: (value: T) => void) =>
  computed({
    get,
    set: update,
  });

const activeTabValue = model(
  () => props.activeTab,
  (value) => emit("update:activeTab", value),
);
const logSearchQueryValue = model(
  () => props.logSearchQuery,
  (value) => emit("update:logSearchQuery", value),
);
const scriptContentValue = model(
  () => props.scriptContent,
  (value) => emit("update:scriptContent", value),
);
const searchQueryValue = model(
  () => props.searchQuery,
  (value) => emit("update:searchQuery", value),
);
const selectionModeValue = model(
  () => props.selectionMode,
  (value) => emit("update:selectionMode", value),
);
const showSearchValue = model(
  () => props.showSearch,
  (value) => emit("update:showSearch", value),
);
const statusFilterValue = model(
  () => props.statusFilter,
  (value) => emit("update:statusFilter", value),
);

const workspaceRef = ref<TaskDesktopLayoutExpose | null>(null);

defineExpose({
  clear: () => workspaceRef.value?.clear?.(),
  focus: () => workspaceRef.value?.focus?.(),
  init: (loader: TaskLogFetcher) => {
    workspaceRef.value?.init?.(loader);
  },
  reset: () => workspaceRef.value?.reset?.(),
  scrollToBottom: () => workspaceRef.value?.scrollToBottom?.(),
  setSearch: (query: string, jumpToNext: boolean) => {
    workspaceRef.value?.setSearch?.(query, jumpToNext);
  },
  toggleWrap: () => workspaceRef.value?.toggleWrap?.(),
  write: (data: unknown) => workspaceRef.value?.write?.(data),
  writeln: (data: string) => workspaceRef.value?.writeln?.(data),
});
</script>

<style scoped>
.task-desk {
  display: flex;
  flex: 1;
  min-width: 0;
  min-height: 0;
  background: transparent;
}
.task-desk-inspector {
  min-width: 0;
  border: 0;
  border-radius: 0;
  background: transparent;
}

.task-first-run {
  display: flex;
  flex: 1;
  gap: 80px;
  min-width: 0;
  padding: 36px;
  overflow: auto;
  background: var(--bg-card);
}
.task-first-copy {
  display: flex;
  flex: 1.2;
  flex-direction: column;
}
.task-first-copy > h1 {
  margin: 0;
  font-size: 30px;
  font-weight: 650;
  letter-spacing: -0.035em;
}
.task-first-message {
  margin: auto 0;
  padding: 56px 0 90px;
}
.task-first-message h2 {
  margin: 0;
  font-size: clamp(30px, 3.3vw, 48px);
  line-height: 1.4;
  font-weight: 600;
  letter-spacing: -0.035em;
}
.task-first-message p {
  margin: 24px 0;
  font-size: 14px;
  line-height: 1.9;
  color: var(--text-secondary);
}
.task-first-actions {
  display: flex;
  flex-wrap: wrap;
  gap: 12px;
}
.task-first-actions :deep(.el-button) {
  min-height: 42px;
  margin-left: 0;
}
.task-first-guide {
  display: flex;
  flex: 1;
  max-width: 420px;
  flex-direction: column;
  justify-content: center;
}
.task-first-guide > h2 {
  margin: 0 0 24px;
  font-size: 16px;
  font-weight: 600;
}
.task-first-guide > div {
  display: flex;
  gap: 18px;
  padding: 24px 0;
  border-top: 1px solid var(--border-light);
}
.task-first-guide > div > span {
  margin-top: 3px;
  font-size: 23px;
  color: var(--brand-primary);
  flex-shrink: 0;
}
.task-first-guide h3 {
  margin: 0 0 9px;
  font-size: 14px;
  font-weight: 600;
}
.task-first-guide p {
  margin: 0;
  font-size: 13px;
  color: var(--text-secondary);
  line-height: 1.8;
}
@media (max-width: 1000px) {
  .task-first-run {
    gap: 36px;
  }
}
</style>
