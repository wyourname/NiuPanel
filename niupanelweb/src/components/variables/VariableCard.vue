<template>
  <article
    class="variable-card"
    :class="{
      'is-selected': selected,
      'is-disabled': !row.enabled,
      'is-drag-over': dragOver,
      'is-dragging': touchDragging,
    }"
    :data-variable-id="row.id"
    :data-index="index"
    :draggable="!searchQuery"
    @click="emit('card-click', row)"
    @dragstart="emit('drag-start', index)"
    @dragover.prevent="emit('drag-over', index)"
    @drop.prevent="emit('drop', index)"
    @dragend="emit('drag-end')"
    @touchstart="emit('touch-start', $event, index)"
    @touchmove="emit('touch-move', $event)"
    @touchend="emit('touch-end')"
    @touchcancel="emit('touch-end')"
  >
    <div class="variable-mobile-row">
      <button
        type="button"
        class="collection-icon-button variable-mobile-select"
        :class="{ 'is-selected': selected }"
        :aria-label="`${selected ? '取消选择' : '选择'}变量 ${row.key}`"
        :aria-pressed="selected"
        @click.stop="emit('selection-change', row)"
        @touchstart.stop
        @touchmove.stop
        @touchend.stop
      >
        <span :class="selected ? 'i-ep-check' : 'i-ep-key'" />
      </button>
      <button
        type="button"
        class="variable-mobile-identity"
        :aria-label="`编辑变量 ${row.key}`"
        @click.stop="emit('card-click', row)"
      >
        <strong>{{ row.key }}</strong>
        <span v-if="row.remarks" class="variable-mobile-remark">{{
          row.remarks
        }}</span>
        <span
          v-if="!row.enabled || row.scope !== 'Global'"
          class="variable-mobile-binding"
          ><span v-if="!row.enabled" class="variable-disabled">已停用</span
          ><span v-if="!row.enabled && row.scope !== 'Global'"> · </span
          ><span v-if="row.scope !== 'Global'">{{ taskNames }}</span></span
        >
      </button>
      <button
        type="button"
        class="collection-icon-button"
        :aria-label="`${valueVisible ? '隐藏' : '显示'}变量值 ${row.key}`"
        :disabled="valueLoading"
        @click.stop="emit('toggle-value', row.id)"
        @touchstart.stop
        @touchend.stop
      >
        <span
          :class="
            valueLoading
              ? 'i-ep-loading animate-spin'
              : valueVisible
                ? 'i-ep-hide'
                : 'i-ep-view'
          "
        />
      </button>
      <el-dropdown trigger="click" @command="handleCommand"
        ><button
          type="button"
          class="collection-icon-button"
          :aria-label="`更多操作 ${row.key}`"
          @click.stop
          @touchstart.stop
          @touchend.stop
        >
          <span class="i-ep-more-filled" /></button
        ><template #dropdown
          ><el-dropdown-menu class="modern-dropdown">
            <el-dropdown-item command="edit"
              ><span class="i-ep-edit mr-2" />编辑变量</el-dropdown-item
            >
            <el-dropdown-item command="copy" :disabled="valueLoading"
              ><span
                class="i-ep-copy-document mr-2"
              />复制变量值</el-dropdown-item
            >
            <el-dropdown-item command="toggle"
              ><span
                :class="row.enabled ? 'i-ep-close' : 'i-ep-check'"
                class="mr-2"
              />{{ row.enabled ? "停用变量" : "启用变量" }}</el-dropdown-item
            >
            <el-dropdown-item command="delete" divided
              ><span class="i-ep-delete mr-2" />删除变量</el-dropdown-item
            >
          </el-dropdown-menu></template
        ></el-dropdown
      >
    </div>
    <div
      v-if="valueVisible"
      class="variable-mobile-value"
      @click.stop
      @touchstart.stop
      @touchend.stop
    >
      <code>{{ row.value ?? "" }}</code
      ><button
        type="button"
        class="collection-icon-button"
        :aria-label="`复制变量值 ${row.key}`"
        :disabled="valueLoading"
        @click="emit('copy-value', row.id)"
      >
        <span class="i-ep-copy-document" />
      </button>
    </div>
  </article>
</template>
<script setup lang="ts">
import type { VariablePageRow } from "../../composables/useVariablePageData";

const props = defineProps<{
  row: VariablePageRow;
  index: number;
  selected: boolean;
  dragOver: boolean;
  searchQuery: string;
  taskNames: string;
  touchDragging: boolean;
  valueLoading: boolean;
  valueVisible: boolean;
}>();

const emit = defineEmits<{
  (event: "card-click", row: VariablePageRow): void;
  (event: "copy-value", id: number): void;
  (event: "delete", row: VariablePageRow): void;
  (event: "drag-end"): void;
  (event: "drag-over", index: number): void;
  (event: "drag-start", index: number): void;
  (event: "drop", index: number): void;
  (event: "edit", row: VariablePageRow): void;
  (event: "selection-change", row: VariablePageRow): void;
  (event: "status-change", row: VariablePageRow, value: unknown): void;
  (event: "toggle-value", id: number): void;
  (event: "touch-end"): void;
  (event: "touch-move", touchEvent: TouchEvent): void;
  (event: "touch-start", touchEvent: TouchEvent, index: number): void;
}>();
const handleCommand = (command: unknown) => {
  if (command === "edit") emit("edit", props.row);
  else if (command === "delete") emit("delete", props.row);
  else if (command === "copy") emit("copy-value", props.row.id);
  else if (command === "toggle")
    emit("status-change", props.row, !props.row.enabled);
};
</script>
<style scoped>
.variable-card {
  border-bottom: 1px solid var(--border-light);
  background: var(--bg-card);
  transition: background-color 0.16s ease;
}
.variable-card.is-selected,
.variable-card.is-dragging {
  background: var(--bg-soft);
}
.variable-card.is-disabled .variable-mobile-identity {
  opacity: 0.6;
}
.variable-card.is-drag-over {
  outline: 1px solid var(--el-color-primary);
  outline-offset: -1px;
}
.variable-mobile-row {
  display: flex;
  align-items: center;
  gap: 4px;
  min-height: 80px;
  padding: 8px 8px;
}
.variable-mobile-select {
  color: var(--el-color-primary);
}
.variable-mobile-select.is-selected {
  background: var(--accent-subtle-bg);
}
.variable-mobile-identity {
  display: flex;
  flex: 1;
  min-width: 0;
  flex-direction: column;
  gap: 4px;
  padding-block: 4px;
  border: 0;
  background: transparent;
  text-align: left;
  cursor: pointer;
}
.variable-mobile-identity strong {
  overflow: hidden;
  text-overflow: ellipsis;
  white-space: nowrap;
  color: var(--text-default);
  font: 600 13px var(--font-mono);
}
.variable-mobile-remark,
.variable-mobile-binding {
  overflow: hidden;
  text-overflow: ellipsis;
  white-space: nowrap;
  color: var(--text-secondary);
  font-size: 12px;
  line-height: 1.4;
}
.variable-disabled {
  color: var(--danger-subtle-text);
}
.variable-mobile-value {
  display: flex;
  align-items: center;
  gap: 8px;
  margin-inline: 60px 12px;
  padding: 0 0 8px;
}
.variable-mobile-value code {
  flex: 1;
  min-width: 0;
  overflow-wrap: anywhere;
  color: var(--text-default);
  font: 12px/1.6 var(--font-mono);
}
</style>
