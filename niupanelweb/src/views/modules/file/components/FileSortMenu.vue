<template>
  <el-dropdown trigger="click" @command="handleCommand">
    <button
      type="button"
      class="collection-icon-button file-sort-menu"
      aria-label="文件排序"
      :title="`排序：${sortLabel}`"
    >
      <span class="i-ep-sort" aria-hidden="true" />
    </button>
    <template #dropdown
      ><el-dropdown-menu class="modern-dropdown">
        <el-dropdown-item
          v-for="option in FILE_SORT_OPTIONS"
          :key="option.value"
          :command="option.value"
          ><span
            :class="sortMode === option.value ? 'i-ep-check' : option.icon"
            class="mr-2"
            aria-hidden="true"
          />{{ option.label }}</el-dropdown-item
        >
      </el-dropdown-menu></template
    >
  </el-dropdown>
</template>
<script setup lang="ts">
import { computed } from "vue";
import {
  FILE_SORT_OPTIONS,
  getFileSortLabel,
  isFileSortMode,
  type FileSortMode,
} from "../utils/fileSort";
const props = defineProps<{ sortMode: FileSortMode }>();
const emit = defineEmits<{
  (event: "update:sortMode", value: FileSortMode): void;
}>();
const sortLabel = computed(() => getFileSortLabel(props.sortMode));
const handleCommand = (command: unknown) => {
  if (isFileSortMode(command)) emit("update:sortMode", command);
};
</script>
<style scoped>
.file-sort-menu {
  width: 32px;
  min-height: 32px;
  font-size: 14px;
}
</style>
