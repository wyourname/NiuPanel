<template>
  <div
    class="task-desk-row"
    :class="{ 'is-active': selected, 'is-disabled': !task.enabled }"
    :data-status="task.status"
    @click="emit('open')"
  >
    <div v-if="selectionMode" class="task-row-selection" @click.stop>
      <el-checkbox
        :model-value="selected"
        :aria-label="`选择${task.name}`"
        @change="emit('select', Boolean($event))"
      />
    </div>
    <button type="button" class="task-row-identity" @click.stop="emit('open')">
      <span class="task-row-env" :title="environmentLabel"
        ><span :class="getEnvIcon"></span
      ></span>
      <span class="task-row-name"
        ><strong
          >{{ task.name
          }}<span
            v-if="task.is_pinned"
            class="i-ep-top task-row-pin"
            title="已置顶"
          ></span></strong
        ><span class="task-row-path">{{
          task.path || task.command || environmentLabel
        }}</span></span
      >
    </button>
    <span class="task-row-status"
      ><span class="task-status-label"
        ><span class="task-state-dot" :class="statusDotClass"></span
        >{{ task.enabled ? statusText : "已禁用" }}</span
      ></span
    >
    <span class="task-row-schedule"
      >{{ scheduleInfo }}<small>{{ environmentLabel }}</small></span
    >
    <span class="task-row-next"
      >{{ nextRunText || "—"
      }}<small>{{
        formatLastTime === "尚未运行"
          ? formatLastTime
          : `上次 ${formatLastTime}`
      }}</small></span
    >
    <div v-if="!selectionMode" class="task-row-actions" @click.stop>
      <button
        v-if="
          task.status === 'Running' ||
          (task.enabled && task.status !== 'Paused')
        "
        type="button"
        class="task-row-run"
        :class="{ 'is-stop': task.status === 'Running' }"
        :aria-label="`${task.status === 'Running' ? '停止执行' : primaryActionLabel}：${task.name}`"
        @click="primaryAction"
      >
        <span
          :class="
            task.status === 'Running' ? 'i-ep-switch-button' : primaryActionIcon
          "
          aria-hidden="true"
        ></span>
        <span>{{
          task.status === "Running" ? "停止" : primaryActionLabel
        }}</span>
      </button>
      <button
        type="button"
        class="task-row-shortcut"
        :aria-label="`查看日志：${task.name}`"
        @click="emit('open')"
      >
        <span class="i-ep-document" aria-hidden="true"></span><span>日志</span>
      </button>
      <button
        type="button"
        class="task-row-shortcut"
        :aria-label="`编辑脚本：${task.name}`"
        @click="emit('command', 'script')"
      >
        <span class="i-ep-edit-pen" aria-hidden="true"></span><span>脚本</span>
      </button>
      <button
        type="button"
        class="task-row-shortcut"
        :aria-label="`编辑任务：${task.name}`"
        @click="emit('command', 'edit')"
      >
        <span class="i-ep-setting" aria-hidden="true"></span><span>设置</span>
      </button>
      <el-dropdown
        trigger="click"
        placement="bottom-end"
        @command="emit('command', $event)"
      >
        <button
          type="button"
          class="task-row-more"
          :aria-label="`更多操作：${task.name}`"
        >
          <span class="i-ep-more-filled"></span>
        </button>
        <template #dropdown
          ><el-dropdown-menu>
            <el-dropdown-item command="new_log_window"
              >新开日志窗口</el-dropdown-item
            >
            <el-dropdown-item command="vars">环境变量</el-dropdown-item>
            <el-dropdown-item command="cron">定时规则</el-dropdown-item>
            <el-dropdown-item :command="task.enabled ? 'disable' : 'enable'">{{
              task.enabled ? "禁用任务" : "启用任务"
            }}</el-dropdown-item>
            <el-dropdown-item command="share">分享任务</el-dropdown-item>
            <el-dropdown-item command="pin">{{
              task.is_pinned ? "取消置顶" : "置顶任务"
            }}</el-dropdown-item>
            <el-dropdown-item command="select">多选该任务</el-dropdown-item>
            <el-dropdown-item command="delete" divided
              >删除任务</el-dropdown-item
            >
          </el-dropdown-menu></template
        >
      </el-dropdown>
    </div>
  </div>
</template>
<script setup lang="ts">
import { toRef } from "vue";
import type { Task } from "@/types";
import { useTaskCardPresentation } from "@/composables/useTaskCardPresentation";
const props = defineProps<{
  task: Task;
  selected: boolean;
  selectionMode: boolean;
}>();
const emit = defineEmits<{
  (event: "open"): void;
  (event: "select", selected: boolean): void;
  (event: "run", id: number): void;
  (event: "command", command: unknown): void;
}>();
const {
  getEnvIcon,
  environmentLabel,
  statusText,
  statusDotClass,
  scheduleInfo,
  nextRunText,
  formatLastTime,
  primaryActionIcon,
  primaryActionLabel,
} = useTaskCardPresentation(toRef(props, "task"));
const primaryAction = () => {
  if (props.task.status === "Running") emit("command", "stop");
  else emit("run", props.task.id);
};
</script>
<style scoped>
.task-desk-row {
  position: relative;
  display: grid;
  grid-template-columns: var(--task-columns);
  align-items: center;
  gap: 16px;
  min-width: 0;
  min-height: 56px;
  padding: 7px 16px;
  border-bottom: 1px solid var(--border-light);
  font-size: 13px;
  color: var(--text-default);
  transition: background-color 0.14s ease;
}
.task-desk-row:hover {
  background: var(--bg-subtle);
}
.task-desk-row.is-active {
  background: var(--accent-subtle-bg);
}
.task-row-identity {
  display: flex;
  align-items: center;
  gap: 12px;
  min-width: 0;
  min-height: 38px;
  text-align: left;
}
.task-row-env {
  display: grid;
  place-items: center;
  flex-shrink: 0;
  width: 32px;
  height: 32px;
  border: 1px solid var(--border-light);
  border-radius: 7px;
  background: var(--bg-subtle);
  font-size: 17px;
}
.task-row-name {
  display: grid;
  gap: 3px;
  min-width: 0;
}
.task-row-name strong {
  display: flex;
  align-items: center;
  gap: 6px;
  min-width: 0;
  overflow: hidden;
  text-overflow: ellipsis;
  white-space: nowrap;
  font-size: 13.5px;
  font-weight: 600;
  color: var(--text-default);
}
.task-row-path {
  overflow: hidden;
  text-overflow: ellipsis;
  white-space: nowrap;
  font-family: var(--font-mono);
  font-size: 11px;
  color: var(--text-muted);
}
.task-row-pin {
  color: var(--text-muted);
  font-size: 11px;
  flex-shrink: 0;
}
.task-row-status {
  display: flex;
  align-items: center;
  gap: 6px;
  font-size: 12px;
  white-space: nowrap;
}
.task-state-dot {
  width: 6px;
  height: 6px;
  flex-shrink: 0;
  border-radius: 50%;
}
.task-row-schedule,
.task-row-next {
  display: grid;
  gap: 3px;
  font-size: 12.5px;
  color: var(--text-default);
  font-variant-numeric: tabular-nums;
}
.task-desk-row small {
  font-size: 11px;
  color: var(--text-muted);
}
.task-row-actions {
  display: flex;
  align-items: center;
  justify-content: flex-end;
  gap: 2px;
  white-space: nowrap;
}
.task-row-actions button {
  display: inline-flex;
  align-items: center;
  justify-content: center;
  min-height: 30px;
  gap: 4px;
  border: 1px solid transparent;
  border-radius: 6px;
  font-size: 12px;
  font-weight: 500;
  transition:
    background-color 0.14s ease,
    border-color 0.14s ease,
    color 0.14s ease;
}
.task-row-run,
.task-row-shortcut {
  padding: 0 7px;
  background: transparent;
  color: var(--text-muted);
}
.task-desk-row:hover .task-row-shortcut {
  color: var(--text-secondary);
}
.task-row-run {
  color: var(--brand-primary);
  font-weight: 600;
}
.task-row-run.is-stop {
  color: var(--danger-subtle-text);
}
.task-row-run:hover,
.task-row-shortcut:hover,
.task-row-more:hover {
  border-color: var(--border-light);
  background: var(--bg-card);
  color: var(--text-default);
}
.task-row-run:hover {
  color: var(--brand-primary);
  background: var(--accent-subtle-bg);
  border-color: var(--accent-subtle-border);
}
.task-row-run.is-stop:hover {
  border-color: transparent;
  background: var(--danger-subtle-bg);
  color: var(--danger-subtle-text);
}
.task-row-actions button:focus-visible,
.task-row-identity:focus-visible {
  outline: 2px solid var(--brand-primary);
  outline-offset: 2px;
}
.task-row-more {
  width: 30px;
  color: var(--text-muted);
}
.task-row-selection {
  position: absolute;
  left: -19px;
  top: 18px;
}
.is-disabled .task-row-name strong {
  color: var(--text-muted);
}
@container (max-width:1100px) {
  .task-row-next {
    display: none;
  }
}
@container (max-width:850px) {
  .task-row-schedule {
    display: none;
  }
}
@container (max-width:700px) {
  .task-desk-row {
    min-height: 58px;
    gap: 8px;
    padding: 8px 14px;
  }
  .task-row-actions {
    grid-column: 1 / -1;
    flex-wrap: wrap;
    gap: 4px;
  }
  .task-row-actions button {
    min-height: 34px;
  }
  .task-row-identity {
    gap: 9px;
  }
  .task-row-name strong {
    font-size: 13px;
  }
  .task-row-selection {
    left: 2px;
  }
}
html[data-density="compact"] .task-desk-row {
  min-height: 48px;
  padding-top: 5px;
  padding-bottom: 5px;
}

.task-status-label {
  display: inline-flex;
  align-items: center;
  gap: 5px;
  min-height: 22px;
  padding: 0 8px;
  border-radius: 999px;
  background: var(--bg-subtle);
  color: var(--text-secondary);
  font-size: 11.5px;
  font-weight: 500;
}
.task-desk-row[data-status="Running"] .task-status-label {
  background: var(--success-subtle-bg);
  color: var(--success-subtle-text);
}
.task-desk-row[data-status="Failed"] .task-status-label {
  background: var(--danger-subtle-bg);
  color: var(--danger-subtle-text);
}
.task-desk-row[data-status="Failed"] .task-row-run {
  color: var(--danger-subtle-text);
}
</style>
