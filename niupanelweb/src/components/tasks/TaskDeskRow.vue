<template>
  <div
    class="task-desk-row"
    :class="{
      'is-active': selected,
      'is-disabled': !task.enabled,
      'is-pinned': task.is_pinned,
      'is-selecting': selectionMode,
    }"
    :data-status="task.status"
    @click="emit('open')"
  >
    <div class="task-row-leading">
      <button
        v-if="selectionMode"
        type="button"
        class="task-check-btn"
        :aria-label="`选择${task.name}`"
        :aria-pressed="selected"
        @click.stop="emit('select', !selected)"
      >
        <span class="task-checkbox" :class="{ 'is-checked': selected }">
          <span v-if="selected" class="i-ep-check text-[10px]" />
        </span>
      </button>
      <button type="button" class="task-row-identity" @click.stop="emit('open')">
        <span class="task-row-env" :title="environmentLabel"
          ><span :class="getEnvIcon"></span
        ></span>
        <span class="task-row-name"
          ><strong
            ><span class="task-row-title-text">{{ task.name }}</span
            ><span
              v-if="task.is_pinned"
              class="task-row-pin-badge"
              title="已置顶"
            >
              <span class="i-ep-top" aria-hidden="true"></span>
              <span>置顶</span>
            </span></strong
          ><span class="task-row-path">{{
            task.path || task.command || environmentLabel
          }}</span></span
        >
      </button>
    </div>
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
          ><el-dropdown-menu class="modern-dropdown">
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
            <el-dropdown-item command="pin">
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
.task-desk-row.is-selecting {
  cursor: pointer;
}
.task-desk-row:hover {
  background: var(--bg-subtle);
}
.task-desk-row.is-pinned:not(.is-active) {
  background: color-mix(in srgb, var(--warning-subtle-bg) 42%, var(--bg-card));
  box-shadow: inset 3px 0 0 var(--warning-subtle-text);
}
.task-desk-row.is-pinned:not(.is-active):hover {
  background: color-mix(in srgb, var(--warning-subtle-bg) 65%, var(--bg-subtle));
}
.task-desk-row.is-active {
  background: var(--accent-subtle-bg);
  box-shadow: inset 3px 0 0 var(--brand-primary);
}
.task-row-leading {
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
.task-desk-row:hover .task-checkbox,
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
.task-checkbox.is-checked {
  border-color: var(--button-primary-bg);
  background: var(--button-primary-bg);
}
.task-row-identity {
  display: flex;
  flex: 1;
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
.task-row-title-text {
  min-width: 0;
  overflow: hidden;
  text-overflow: ellipsis;
}
.task-row-pin-badge {
  display: inline-flex;
  align-items: center;
  gap: 2px;
  flex-shrink: 0;
  height: 18px;
  padding: 0 6px;
  border-radius: 999px;
  background: var(--warning-subtle-bg);
  color: var(--warning-subtle-text);
  font-size: 11px;
  font-weight: 600;
  line-height: 1;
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
