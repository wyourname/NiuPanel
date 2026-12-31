<template>
  <div class="task-bulk-toolbar" role="region" aria-label="批量任务操作">
    <div class="task-bulk-toolbar__summary">
      <span class="task-bulk-count">
        <template v-if="selectedCount > 0">
          已选 <strong>{{ selectedCount }}</strong> / {{ totalCount }} 项
        </template>
        <template v-else>点击下方任务行以多选</template>
      </span>
      <button
        type="button"
        class="task-bulk-ghost"
        :disabled="totalCount === 0"
        @click="emit('select-all')"
      >
        {{ isAllSelected ? "取消全选" : "全选" }}
      </button>
      <button
        type="button"
        class="task-bulk-ghost"
        @click="emit('cancel-selection')"
      >
        退出多选
      </button>
    </div>

    <div class="task-bulk-toolbar__actions">
      <button
        type="button"
        class="task-bulk-btn is-primary"
        :disabled="!hasSelection"
        @click="emit('bulk-run')"
      >
        <span class="i-ep-video-play" aria-hidden="true"></span>
        <span>运行</span>
      </button>
      <button
        type="button"
        class="task-bulk-btn"
        :disabled="!hasSelection"
        @click="emit('bulk-stop')"
      >
        <span class="i-ep-switch-button" aria-hidden="true"></span>
        <span>停止</span>
      </button>
      <button
        type="button"
        class="task-bulk-btn"
        :disabled="!hasSelection"
        @click="emit('bulk-pause')"
      >
        <span class="i-ep-video-pause" aria-hidden="true"></span>
        <span>暂停</span>
      </button>

      <span class="task-bulk-divider" aria-hidden="true"></span>

      <button
        type="button"
        class="task-bulk-btn"
        :disabled="!hasSelection"
        @click="emit('bulk-enable')"
      >
        <span class="i-ep-check" aria-hidden="true"></span>
        <span>启用</span>
      </button>
      <button
        type="button"
        class="task-bulk-btn"
        :disabled="!hasSelection"
        @click="emit('bulk-disable')"
      >
        <span class="i-ep-turn-off" aria-hidden="true"></span>
        <span>禁用</span>
      </button>

      <span class="task-bulk-divider" aria-hidden="true"></span>

      <el-dropdown
        trigger="click"
        :disabled="!hasSelection"
        @command="handleBulkMoreCommand"
      >
        <button
          type="button"
          class="task-bulk-btn"
          :disabled="!hasSelection"
          aria-label="更多批量操作"
        >
          <span class="i-ep-more-filled" aria-hidden="true"></span>
          <span>更多</span>
        </button>
        <template #dropdown>
          <el-dropdown-menu class="modern-dropdown">
            <el-dropdown-item command="resume">
              <div class="flex items-center gap-2">
                <span
                  class="i-ep-refresh text-secondary"
                  aria-hidden="true"
                ></span>
                恢复运行
              </div>
            </el-dropdown-item>
            <el-dropdown-item command="pin">
              <div class="flex items-center gap-2">
                <span class="i-ep-top text-secondary" aria-hidden="true"></span>
                置顶任务
              </div>
            </el-dropdown-item>
            <el-dropdown-item command="unpin">
              <div class="flex items-center gap-2">
                <span
                  class="i-ep-bottom text-secondary"
                  aria-hidden="true"
                ></span>
                取消置顶
              </div>
            </el-dropdown-item>
            <el-dropdown-item command="share" divided>
              <div class="flex items-center gap-2">
                <span
                  class="i-ep-share text-secondary"
                  aria-hidden="true"
                ></span>
                分享选中
              </div>
            </el-dropdown-item>
          </el-dropdown-menu>
        </template>
      </el-dropdown>

      <button
        type="button"
        class="task-bulk-btn is-danger"
        :disabled="!hasSelection"
        @click="emit('bulk-more-command', 'delete')"
      >
        <span class="i-ep-delete" aria-hidden="true"></span>
        <span>删除</span>
      </button>
    </div>
  </div>
</template>

<script setup lang="ts">
import { computed } from "vue";
import {
  isTaskBulkMoreCommand,
  type TaskBulkMoreCommand,
} from "../../composables/taskPageTypes";

const props = defineProps<{
  isAllSelected: boolean;
  selectedCount: number;
  totalCount: number;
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
  (event: "select-all"): void;
}>();

const hasSelection = computed(() => props.selectedCount > 0);

const handleBulkMoreCommand = (command: unknown) => {
  if (command === "pin") {
    emit("bulk-pin");
    return;
  }
  if (command === "share") {
    emit("bulk-share");
    return;
  }
  if (isTaskBulkMoreCommand(command)) {
    emit("bulk-more-command", command);
  }
};
</script>

<style scoped>
.task-bulk-toolbar {
  display: flex;
  flex-wrap: wrap;
  align-items: center;
  justify-content: space-between;
  gap: 8px 12px;
  min-height: 44px;
  padding: 6px 14px;
  border-bottom: 1px solid var(--accent-subtle-border);
  background: var(--accent-subtle-bg);
  flex-shrink: 0;
}

.task-bulk-toolbar__summary,
.task-bulk-toolbar__actions {
  display: flex;
  flex-wrap: wrap;
  align-items: center;
  gap: 6px;
  min-width: 0;
}

.task-bulk-count {
  margin-right: 4px;
  font-size: 12.5px;
  font-weight: 500;
  color: var(--accent-subtle-text);
  font-variant-numeric: tabular-nums;
  white-space: nowrap;
}

.task-bulk-count strong {
  font-weight: 700;
}

.task-bulk-ghost {
  display: inline-flex;
  align-items: center;
  justify-content: center;
  min-height: 28px;
  padding: 0 8px;
  border: 0;
  border-radius: 6px;
  background: transparent;
  color: var(--text-secondary);
  font: inherit;
  font-size: 12px;
  font-weight: 500;
  cursor: pointer;
  white-space: nowrap;
  transition:
    background-color 0.14s ease,
    color 0.14s ease;
}

.task-bulk-ghost:hover:not(:disabled) {
  background: var(--bg-card);
  color: var(--text-default);
}

.task-bulk-btn {
  display: inline-flex;
  align-items: center;
  justify-content: center;
  gap: 5px;
  min-height: 30px;
  padding: 0 10px;
  border: 1px solid var(--border-light);
  border-radius: 6px;
  background: var(--bg-card);
  color: var(--text-default);
  font: inherit;
  font-size: 12px;
  font-weight: 500;
  cursor: pointer;
  white-space: nowrap;
  transition:
    background-color 0.14s ease,
    border-color 0.14s ease,
    color 0.14s ease;
}

.task-bulk-btn:hover:not(:disabled) {
  border-color: var(--border-base);
  background: var(--bg-subtle);
}

.task-bulk-btn.is-primary {
  border-color: var(--accent-subtle-border);
  color: var(--accent-subtle-text);
  font-weight: 600;
}

.task-bulk-btn.is-primary:hover:not(:disabled) {
  border-color: var(--brand-primary);
  background: var(--bg-card);
}

.task-bulk-btn.is-danger {
  border-color: transparent;
  background: transparent;
  color: var(--danger-subtle-text);
}

.task-bulk-btn.is-danger:hover:not(:disabled) {
  background: var(--danger-subtle-bg);
}

.task-bulk-btn:disabled,
.task-bulk-ghost:disabled {
  opacity: 0.45;
  cursor: not-allowed;
}

.task-bulk-btn:focus-visible,
.task-bulk-ghost:focus-visible {
  outline: 2px solid var(--brand-primary);
  outline-offset: 2px;
}

.task-bulk-divider {
  width: 1px;
  height: 16px;
  margin-inline: 2px;
  background: var(--accent-subtle-border);
  flex-shrink: 0;
}
</style>
