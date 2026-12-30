<template>
  <div
    class="flex-1 overflow-y-auto custom-scrollbar transition-all duration-300"
    :class="isMobile ? 'px-0 py-0' : 'px-2 py-2'"
    :style="
      isMobile
        ? {
            paddingBottom: `${selectedIds.length ? 128 : 16}px`,
          }
        : undefined
    "
    @scroll.passive="handleScroll"
  >
    <div
      v-if="loading && variables.length === 0"
      class="overflow-hidden bg-card"
    >
      <el-skeleton v-for="i in 6" :key="i" animated :loading="true">
        <template #template>
          <div class="flex items-center gap-3 border-b border-light px-3 py-3">
            <el-skeleton-item
              variant="circle"
              style="width: 18px; height: 18px"
            />
            <div class="min-w-0 flex-1">
              <el-skeleton-item variant="text" style="width: 28%" />
              <el-skeleton-item
                variant="text"
                style="width: 70%; margin-top: 8px"
              />
            </div>
            <el-skeleton-item variant="text" style="width: 24%; height: 24px" />
          </div>
        </template>
      </el-skeleton>
    </div>

    <div
      v-else-if="variables.length === 0"
      class="h-full min-h-[280px] flex-col-center text-center"
    >
      <div class="mb-3 h-11 w-11 rounded-lg bg-subtle text-muted flex-center">
        <div class="i-ep-key text-xl"></div>
      </div>
      <h3 class="text-sm font-medium text-secondary">
        {{ searchQuery ? "没有匹配的变量" : "还没有变量" }}
      </h3>
    </div>

    <TransitionGroup
      v-else
      tag="div"
      name="list"
      class="overflow-hidden bg-card"
    >
      <VariableCard
        v-for="(row, index) in variables"
        :key="row.id"
        :drag-over="dragOverIndex === index"
        :index="index"
        :row="row"
        :search-query="searchQuery"
        :selected="selectedIds.includes(row.id)"
        :task-names="
          getTaskNames(
            row.task_ids?.length
              ? row.task_ids
              : row.scope_id
                ? [row.scope_id]
                : [],
          )
        "
        :touch-dragging="touchDragIndex === index"
        :value-loading="isValueLoading(row.id)"
        :value-visible="isValueVisible(row.id)"
        @card-click="emit('card-click', $event)"
        @copy-value="emit('copy-value', $event)"
        @delete="emit('delete', $event)"
        @drag-end="emit('drag-end')"
        @drag-over="emit('drag-over', $event)"
        @drag-start="emit('drag-start', $event)"
        @drop="emit('drop', $event)"
        @edit="emit('edit', $event)"
        @selection-change="emit('selection-change', $event)"
        @status-change="forwardStatusChange"
        @toggle-value="emit('toggle-value', $event)"
        @touch-end="emit('touch-end')"
        @touch-move="emit('touch-move', $event)"
        @touch-start="forwardTouchStart"
      />
    </TransitionGroup>

    <div
      v-if="loading && variables.length > 0"
      class="flex justify-center py-5 text-primary"
    >
      <div class="i-ep-loading animate-spin text-2xl opacity-50"></div>
    </div>

    <div
      v-if="hasMore && variables.length > 0 && !loading"
      class="py-3 text-center"
    >
      <button
        type="button"
        class="collection-button"
        @click="emit('load-more')"
      >
        加载更多变量
      </button>
    </div>
  </div>
</template>

<script setup lang="ts">
import type { VariablePageRow } from "../../composables/useVariablePageData";
import VariableCard from "./VariableCard.vue";

const props = defineProps<{
  dragOverIndex: number | null;
  getTaskNames: (taskIds?: number[]) => string;
  hasMore: boolean;
  isMobile: boolean;
  isValueLoading: (id: number) => boolean;
  isValueVisible: (id: number) => boolean;
  loading: boolean;
  searchQuery: string;
  selectedIds: number[];
  touchDragIndex: number | null;
  variables: VariablePageRow[];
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
  (event: "load-more"): void;
  (event: "selection-change", row: VariablePageRow): void;
  (event: "status-change", row: VariablePageRow, value: unknown): void;
  (event: "toggle-value", id: number): void;
  (event: "touch-end"): void;
  (event: "touch-move", touchEvent: TouchEvent): void;
  (event: "touch-start", touchEvent: TouchEvent, index: number): void;
}>();

const handleScroll = (event: Event) => {
  if (props.loading || !props.hasMore) return;

  const target = event.currentTarget as HTMLElement;
  const remaining =
    target.scrollHeight - target.scrollTop - target.clientHeight;
  if (remaining <= 40) emit("load-more");
};

const forwardStatusChange = (row: VariablePageRow, value: unknown) => {
  emit("status-change", row, value);
};

const forwardTouchStart = (touchEvent: TouchEvent, index: number) => {
  emit("touch-start", touchEvent, index);
};
</script>
