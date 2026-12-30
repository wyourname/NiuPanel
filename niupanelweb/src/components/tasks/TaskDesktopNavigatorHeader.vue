<template>
  <div class="task-library-heading" :class="{ 'is-selecting': selectionMode }">
    <h1 class="sr-only">任务</h1>
    <template v-if="selectionMode">
      <button
        type="button"
        class="desk-secondary-button"
        @click="emit('cancel-selection')"
      >
        <span class="i-ep-arrow-left" aria-hidden="true"></span>退出多选
      </button>
      <span class="task-selection-count">已选 {{ selectedCount }} 项</span>
      <button
        type="button"
        class="desk-secondary-button"
        @click="emit('select-all')"
      >
        {{ isAllSelected ? "取消全选" : "选择全部" }}
      </button>
    </template>
    <template v-else>
      <label class="task-desk-search"
        ><span class="i-ep-search" aria-hidden="true"></span
        ><input
          v-model="searchValue"
          type="search"
          aria-label="搜索任务名称、脚本或环境"
          placeholder="搜索任务、脚本或环境"
      /></label>
      <div class="task-library-filters"><slot name="filters" /></div>
      <div class="task-library-actions">
        <button
          type="button"
          class="desk-secondary-button task-batch-button"
          aria-label="批量操作"
          @click="selectionModeValue = true"
        >
          <span class="i-ep-finished" aria-hidden="true"></span
          ><span>多选</span>
        </button>
        <el-button type="primary" @click="emit('create')">新建任务</el-button>
      </div>
    </template>
  </div>
</template>

<script setup lang="ts">
import { computed } from "vue";
const props = defineProps<{
  isAllSelected: boolean;
  searchQuery: string;
  selectedCount: number;
  selectionMode: boolean;
}>();
const emit = defineEmits<{
  (event: "cancel-selection"): void;
  (event: "create"): void;
  (event: "select-all"): void;
  (event: "update:searchQuery", value: string): void;
  (event: "update:selectionMode", value: boolean): void;
}>();
const searchValue = computed({
  get: () => props.searchQuery,
  set: (value: string) => emit("update:searchQuery", value),
});
const selectionModeValue = computed({
  get: () => props.selectionMode,
  set: (value: boolean) => emit("update:selectionMode", value),
});
</script>
<style scoped>
.task-library-heading {
  display: flex;
  align-items: center;
  flex-wrap: nowrap;
  min-width: 0;
  min-height: 52px;
  column-gap: 12px;
  row-gap: 8px;
  padding: 6px 0 10px;
  flex-shrink: 0;
}
.task-library-filters {
  flex: 0 0 auto;
  min-width: 0;
}
.task-library-actions {
  display: flex;
  flex-shrink: 0;
  align-items: center;
  min-width: 0;
  margin-left: auto;
  gap: 8px;
}
.task-desk-search {
  display: flex;
  flex: 0 1 280px;
  align-items: center;
  gap: 8px;
  min-width: 160px;
  height: 36px;
  padding: 0 11px;
  border: 1px solid var(--border-light);
  border-radius: 8px;
  background: var(--bg-card);
  color: var(--text-muted);
  box-shadow: var(--shadow-sm);
  transition:
    border-color 0.15s ease,
    box-shadow 0.15s ease;
}
.task-desk-search:hover {
  border-color: var(--border-base);
}
.task-desk-search:focus-within {
  border-color: var(--brand-primary);
  box-shadow: var(--focus-ring);
}
.task-desk-search > span {
  flex-shrink: 0;
  font-size: 14px;
}
.task-desk-search input {
  min-width: 0;
  width: 100%;
  height: 100%;
  border: 0;
  outline: 0;
  background: transparent;
  color: var(--text-default);
  font-size: 13px;
}
.task-desk-search input::placeholder {
  color: var(--text-muted);
}
.task-library-actions :deep(.el-button) {
  min-height: 34px;
  padding: 0 13px;
}
.task-selection-count {
  margin-right: auto;
  font-size: 13px;
  font-weight: 600;
}
@container (max-width: 680px) {
  .task-library-heading {
    flex-wrap: wrap;
  }
  .task-library-filters {
    order: 3;
    flex-basis: 100%;
  }
  .task-desk-search {
    flex: 1;
    max-width: none;
  }
}
@container (max-width:560px) {
  .task-library-heading {
    gap: 8px;
  }
  .task-library-heading.is-selecting {
    flex-wrap: wrap;
  }
  .task-library-actions {
    gap: 6px;
  }
  .task-desk-search {
    flex: 1;
    min-width: 0;
  }
  .task-batch-button span:last-child {
    display: none;
  }
}
</style>
