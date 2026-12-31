<template>
  <div
    v-if="isMobile"
    class="task-list-item-main flex items-center gap-3 px-3 py-3"
  >
    <button
      v-if="selectionMode"
      type="button"
      class="h-8 w-8 shrink-0 rounded-md flex-center self-center"
      aria-label="选择任务"
      :aria-pressed="isSelected"
      @click.stop="emit('selection-change', !isSelected)"
    >
      <span
        class="task-mobile-checkbox"
        :class="{ 'is-checked': isSelected }"
      >
        <span v-if="isSelected" class="i-ep-check text-xs" />
      </span>
    </button>
    <span
      class="mt-1.5 h-2 w-2 shrink-0 self-start rounded-full"
      :class="statusDotClass"
      aria-hidden="true"
    ></span>
    <div class="task-mobile-content min-w-0 flex-1">
      <div class="task-mobile-title flex min-w-0 items-center gap-2">
        <span
          class="min-w-0 flex-1 truncate text-sm font-semibold text-default"
          >{{ task.name }}</span
        >
        <span v-if="!task.enabled" class="text-xs text-muted shrink-0"
          >已停用</span
        >
        <span
          v-if="task.is_pinned"
          class="warning-subtle inline-flex shrink-0 items-center gap-0.5 rounded px-1.5 py-0.5 text-[11px] font-semibold leading-none"
          aria-label="已置顶"
        >
          <span class="i-ep-top text-[10px]" aria-hidden="true"></span>
          置顶
        </span>
        <span class="shrink-0 text-xs font-medium" :class="statusTextClass">{{
          statusText
        }}</span>
      </div>
      <div
        class="task-mobile-meta truncate text-xs text-muted"
        :title="`${scheduleInfo} · ${environmentLabel}`"
      >
        {{ scheduleInfo }} · {{ environmentLabel }}
      </div>
      <div
        class="task-mobile-time truncate text-xs text-secondary"
        :title="nextRunText ? `下次 ${nextRunText}` : `上次 ${formatLastTime}`"
      >
        <template v-if="nextRunText">下次 {{ nextRunText }}</template>
        <template v-else>上次 {{ formatLastTime }}</template>
      </div>
      <div v-if="!selectionMode" class="task-mobile-actions flex items-center">
        <button
          v-if="
            task.status === 'Running' ||
            (task.enabled && task.status !== 'Paused')
          "
          type="button"
          class="h-11 rounded-md task-mobile-primary"
          :class="{ 'is-stop': task.status === 'Running' }"
          :aria-label="
            task.status === 'Running' ? '停止执行' : primaryActionLabel
          "
          @click.stop="
            task.status === 'Running' ? emit('stop') : handlePrimaryAction()
          "
        >
          <span
            :class="
              task.status === 'Running'
                ? 'i-ep-switch-button'
                : primaryActionIcon
            "
            aria-hidden="true"
          ></span>
          {{ task.status === "Running" ? "停止" : primaryActionLabel }}
        </button>
        <button type="button" aria-label="查看日志" @click.stop="emit('logs')">
          <span class="i-ep-document" aria-hidden="true"></span>日志
        </button>
        <button type="button" aria-label="编辑任务" @click.stop="emit('edit')">
          <span class="i-ep-setting" aria-hidden="true"></span>设置
        </button>
        <button
          type="button"
          class="h-11 w-11 rounded-md text-muted flex-center hover:bg-soft"
          aria-label="更多操作"
          @click.stop="emit('more-actions')"
        >
          <span class="i-ep-more-filled"></span>
        </button>
      </div>
    </div>
  </div>

  <!-- 桌面端:信息收拢 + 状态胶囊 + 环境图标 -->
  <div v-else class="task-desktop-row group/row">
    <div class="flex shrink-0 items-center gap-2.5">
      <div v-if="selectionMode" class="shrink-0 flex-center">
        <el-checkbox
          :model-value="isSelected"
          class="!mr-0"
          @change="emit('selection-change', !!$event)"
          @click.stop
        />
      </div>

      <div
        class="relative h-9 w-9 shrink-0 rounded-md border border-light bg-subtle text-secondary flex-center"
      >
        <span :class="getEnvIcon" class="text-[17px]"></span>
        <span
          class="absolute -right-1 -top-1 h-2.5 w-2.5 rounded-full border-2 border-card"
          :class="statusDotClass"
          aria-hidden="true"
        ></span>
      </div>
    </div>

    <div class="min-w-0 flex-1">
      <div class="flex min-w-0 items-center gap-1.5">
        <span
          class="truncate text-[13px] font-semibold"
          :class="task.enabled ? 'text-default' : 'text-muted'"
        >
          {{ task.name }}
        </span>
        <span v-if="!task.enabled" class="text-xs shrink-0 text-muted"
          >已停用</span
        >
        <span
          v-if="task.is_pinned"
          class="warning-subtle inline-flex shrink-0 items-center gap-0.5 rounded px-1.5 py-0.5 text-[11px] font-semibold leading-none"
          aria-label="已置顶"
        >
          <span class="i-ep-top text-[10px]" aria-hidden="true"></span>
          置顶
        </span>
      </div>
      <div class="mt-1 flex min-w-0 items-center gap-2 text-[12px] text-muted">
        <span class="min-w-0 flex-1 truncate">
          {{ scheduleInfo }} · {{ environmentLabel }}
        </span>
        <span class="shrink-0 text-[12px] text-muted/80">
          {{ desktopActivityText }}
        </span>
      </div>
    </div>

    <div
      class="task-desktop-row__trailing"
      :class="{
        'has-actions': !selectionMode,
        'is-active': isSelected && !selectionMode,
      }"
    >
      <span
        class="task-desktop-row__status max-w-full truncate rounded px-1.5 py-0.5 text-[12px] font-semibold"
        :class="statusPillClass"
      >
        {{ statusText }}
      </span>

      <div v-if="!selectionMode" class="task-desktop-row__actions">
        <button
          type="button"
          class="h-8 w-8 rounded-md text-primary flex-center transition-colors hover:bg-soft"
          :title="primaryActionLabel"
          :aria-label="primaryActionLabel"
          @click.stop="handlePrimaryAction"
        >
          <span :class="primaryActionIcon"></span>
        </button>
        <button
          type="button"
          class="h-8 w-8 rounded-md text-muted flex-center transition-colors hover:bg-soft hover:text-default"
          title="更多操作"
          aria-label="更多操作"
          @click.stop="openMenuFromButton"
        >
          <span class="i-ep-more-filled"></span>
        </button>
      </div>
    </div>
  </div>
</template>

<script setup lang="ts">
import { computed, toRef } from "vue";
import { useTaskCardPresentation } from "../../composables/useTaskCardPresentation";
import type { Task } from "@/types";

const props = defineProps<{
  isMobile: boolean;
  isSelected: boolean;
  selectionMode: boolean;
  task: Task;
}>();

const emit = defineEmits<{
  (event: "logs"): void;
  (event: "edit"): void;
  (event: "more-actions"): void;
  (event: "run"): void;
  (event: "selection-change", selected: boolean): void;
  (event: "stop"): void;
}>();

const {
  environmentLabel,
  formatLastTime,
  getEnvIcon,
  nextRunText,
  primaryActionLabel,
  primaryActionIcon,
  scheduleInfo,
  statusDotClass,
  statusText,
} = useTaskCardPresentation(toRef(props, "task"));

// 移动端沿用文字色;桌面端用设计系统的 *-subtle 状态胶囊
const statusTextClass = computed(() => {
  if (!props.task.enabled) return "text-muted";
  if (props.task.status === "Running" || props.task.status === "Finished")
    return "text-emerald-600 dark:text-emerald-400";
  if (props.task.status === "Failed") return "text-rose-600 dark:text-rose-400";
  if (props.task.status === "Paused")
    return "text-amber-600 dark:text-amber-400";
  return "text-muted";
});

const statusPillClass = computed(() => {
  if (!props.task.enabled) return "bg-subtle text-muted";
  switch (props.task.status) {
    case "Running":
    case "Finished":
      return "success-subtle";
    case "Failed":
      return "danger-subtle";
    case "Paused":
      return "warning-subtle";
    default:
      return "bg-subtle text-secondary";
  }
});

const desktopActivityText = computed(() => {
  if (props.task.status !== "Running") return formatLastTime.value;
  if (props.task.cpu_usage !== undefined) {
    return `CPU ${props.task.cpu_usage.toFixed(1)}%`;
  }
  if (props.task.memory_usage !== undefined) {
    return `内存 ${(props.task.memory_usage / 1024 / 1024).toFixed(1)}M`;
  }
  return "正在启动";
});

const handlePrimaryAction = () => {
  if (
    props.task.status === "Running" ||
    props.task.status === "Paused" ||
    !props.task.enabled
  ) {
    emit("logs");
    return;
  }
  emit("run");
};

// 桌面端“···”:在按钮位置派发原生 contextmenu,复用行的右键下拉菜单,
// 不持有任何组件实例,避免卸载后访问导致的报错
const openMenuFromButton = (event: MouseEvent) => {
  if (props.isMobile) {
    emit("more-actions");
    return;
  }
  const rect = (event.currentTarget as HTMLElement).getBoundingClientRect();
  (event.currentTarget as HTMLElement).dispatchEvent(
    new MouseEvent("contextmenu", {
      bubbles: true,
      cancelable: true,
      clientX: rect.left + rect.width / 2,
      clientY: rect.bottom,
    }),
  );
};
</script>

<style scoped>
.task-desktop-row {
  position: relative;
  display: grid;
  grid-template-columns: auto minmax(0, 1fr) 68px;
  align-items: center;
  column-gap: 12px;
  min-height: 68px;
  padding: 10px 12px;
}

.task-desktop-row__trailing {
  position: relative;
  display: flex;
  width: 68px;
  height: 32px;
  align-items: center;
  justify-content: flex-end;
}

.task-desktop-row__status,
.task-desktop-row__actions {
  transition: opacity 0.16s ease;
}

.task-desktop-row__actions {
  position: absolute;
  inset: 0;
  display: flex;
  align-items: center;
  justify-content: flex-end;
  gap: 2px;
  opacity: 0;
  pointer-events: none;
}

.task-desktop-row:hover
  .task-desktop-row__trailing.has-actions
  .task-desktop-row__status,
.task-desktop-row:focus-within
  .task-desktop-row__trailing.has-actions
  .task-desktop-row__status,
.task-desktop-row__trailing.has-actions.is-active .task-desktop-row__status {
  opacity: 0;
}

.task-desktop-row:hover
  .task-desktop-row__trailing.has-actions
  .task-desktop-row__actions,
.task-desktop-row:focus-within
  .task-desktop-row__trailing.has-actions
  .task-desktop-row__actions,
.task-desktop-row__trailing.has-actions.is-active .task-desktop-row__actions {
  opacity: 1;
  pointer-events: auto;
}

@media (prefers-reduced-motion: reduce) {
  .task-desktop-row__status,
  .task-desktop-row__actions {
    transition: none;
  }
}

:global(html[data-density="compact"]) .task-desktop-row {
  min-height: 56px;
  padding-block: 6px;
}

.task-mobile-content {
  display: grid;
  grid-template-columns: minmax(0, 1fr) auto;
  column-gap: 8px;
  min-width: 0;
}
.task-mobile-title {
  grid-column: 1 / -1;
  margin-bottom: 5px;
}
.task-mobile-meta {
  grid-column: 1;
  align-self: end;
  line-height: 20px;
}
.task-mobile-time {
  grid-column: 2;
  grid-row: 2;
  align-self: start;
  line-height: 20px;
}
.task-mobile-actions {
  grid-column: 1 / -1;
  gap: 4px;
  margin-top: 6px;
}
.task-mobile-actions button {
  display: inline-flex;
  align-items: center;
  justify-content: center;
  gap: 6px;
  min-width: 44px;
  min-height: 44px;
  padding: 0 10px;
  border-radius: 6px;
  font-size: 13px;
  color: var(--text-secondary);
}
.task-mobile-actions button:hover {
  background: var(--bg-soft);
}
.task-mobile-actions .task-mobile-primary {
  color: var(--brand-primary);
}
.task-mobile-actions .is-stop {
  color: var(--danger-subtle-text);
}
.task-mobile-actions button:focus-visible {
  outline: 2px solid var(--brand-primary);
  outline-offset: -2px;
}
.task-mobile-checkbox {
  display: inline-flex;
  align-items: center;
  justify-content: center;
  width: 18px;
  height: 18px;
  border: 1.5px solid var(--border-base);
  border-radius: 4px;
  background: var(--bg-card);
  color: var(--button-primary-text);
  transition:
    background-color 0.14s ease,
    border-color 0.14s ease;
}
.task-mobile-checkbox.is-checked {
  border-color: var(--button-primary-bg);
  background: var(--button-primary-bg);
}
</style>
