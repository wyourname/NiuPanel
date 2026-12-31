<template>
  <header
    class="collection-toolbar collection-toolbar--unified file-toolbar"
    aria-label="文件工具栏"
  >
    <div class="collection-filter-bar file-toolbar-context">
      <slot name="context" />
      <button
        v-if="!isMobile"
        type="button"
        class="collection-icon-button"
        aria-label="跳转路径"
        title="跳转路径"
        @click="handleDirectoryTools('path')"
      >
        <span class="i-ep-position" />
      </button>
      <el-dropdown
        v-if="isMobile"
        trigger="click"
        @command="handleDirectoryTools"
      >
        <button
          type="button"
          class="collection-icon-button"
          :title="`排序：${sortLabel}`"
          aria-label="目录选项"
        >
          <span class="i-ep-sort" />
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
              />{{ option.label }}</el-dropdown-item
            >
            <el-dropdown-item command="path" divided
              ><span class="i-ep-position mr-2" />跳转路径</el-dropdown-item
            >
          </el-dropdown-menu></template
        >
      </el-dropdown>
    </div>
    <label class="collection-search">
      <span class="i-ep-search" aria-hidden="true" />
      <input
        :value="searchQuery"
        type="search"
        inputmode="search"
        autocomplete="off"
        aria-label="搜索文件名"
        placeholder="搜索文件名"
        @input="handleSearchInput(($event.target as HTMLInputElement).value)"
      />
    </label>
    <div class="collection-actions">
      <div
        v-if="!isMobile"
        class="file-view-switch"
        role="group"
        aria-label="文件显示方式"
      >
        <button
          type="button"
          class="collection-icon-button"
          :class="{ 'is-active': viewMode === 'detail' }"
          :aria-pressed="viewMode === 'detail'"
          aria-label="详情视图"
          title="详情视图"
          @click="emit('update:viewMode', 'detail')"
        >
          <span class="i-ep-list" />
        </button>
        <button
          type="button"
          class="collection-icon-button"
          :class="{ 'is-active': viewMode === 'grid' }"
          :aria-pressed="viewMode === 'grid'"
          aria-label="网格视图"
          title="网格视图"
          @click="emit('update:viewMode', 'grid')"
        >
          <span class="i-ep-grid" />
        </button>
      </div>
      <FileSortMenu
        v-if="!isMobile && viewMode === 'grid'"
        :sort-mode="sortMode"
        @update:sort-mode="emit('update:sortMode', $event)"
      />
      <el-dropdown trigger="click" @command="handleCreateCommand">
        <button
          type="button"
          class="collection-button"
          aria-label="新建文件或目录"
        >
          <span class="i-ep-plus" /><span>新建</span>
        </button>
        <template #dropdown
          ><el-dropdown-menu class="modern-dropdown">
            <el-dropdown-item command="file"
              ><span class="i-ep-document mr-2" />新建文件</el-dropdown-item
            >
            <el-dropdown-item command="directory"
              ><span class="i-ep-folder mr-2" />新建目录</el-dropdown-item
            >
            <el-dropdown-item command="download_url" divided
              ><span class="i-ep-link mr-2" />远程下载</el-dropdown-item
            >
          </el-dropdown-menu></template
        >
      </el-dropdown>
      <button
        type="button"
        class="collection-button is-primary"
        aria-label="上传文件"
        @click="emit('trigger-upload')"
      >
        <span class="i-ep-upload" /><span class="file-upload-label"
          >上传文件</span
        >
      </button>
    </div>
  </header>
</template>
<script setup lang="ts">
import { computed } from "vue";
import { ElMessageBox } from "element-plus";
import FileSortMenu from "./FileSortMenu.vue";
import {
  FILE_SORT_OPTIONS,
  getFileSortLabel,
  isFileSortMode,
  type FileSortMode,
} from "../utils/fileSort";

type FileCreateCommand = "file" | "directory" | "download_url";
type FileViewMode = "detail" | "grid";

const props = defineProps<{
  currentPath: string;
  isMobile: boolean;
  searchQuery: string;
  sortMode: FileSortMode;
  viewMode: FileViewMode;
}>();

const emit = defineEmits<{
  (event: "create-command", command: FileCreateCommand): void;
  (event: "navigate", path: string): void;
  (event: "trigger-upload"): void;
  (event: "update:searchQuery", query: string): void;
  (event: "update:sortMode", mode: FileSortMode): void;
  (event: "update:viewMode", mode: FileViewMode): void;
}>();

const sortLabel = computed(() => getFileSortLabel(props.sortMode));

const isFileCreateCommand = (command: unknown): command is FileCreateCommand =>
  command === "file" || command === "directory" || command === "download_url";

const handleSearchInput = (value: string | number) => {
  emit("update:searchQuery", String(value));
};

const handleCreateCommand = (command: unknown) => {
  if (isFileCreateCommand(command)) emit("create-command", command);
};

const handleSortCommand = (command: unknown) => {
  if (isFileSortMode(command)) emit("update:sortMode", command);
};
const handleDirectoryTools = async (command: string) => {
  if (command !== "path") {
    handleSortCommand(command);
    return;
  }
  try {
    const { value } = await ElMessageBox.prompt(
      "输入相对于根目录的文件夹路径",
      "跳转路径",
      {
        inputValue: props.currentPath,
        confirmButtonText: "打开",
        cancelButtonText: "取消",
        inputPlaceholder: "例如 scripts/tools",
        closeOnClickModal: false,
      },
    );
    emit("navigate", value.trim() || "/");
  } catch {
    /* Cancel keeps the current directory. */
  }
};
</script>

<style scoped>
.file-toolbar-context :deep(.file-breadcrumbs) {
  flex: 1;
  min-width: 0;
}

.file-view-switch {
  display: flex;
  align-items: center;
  gap: 2px;
  margin-right: 4px;
}
.file-view-switch .is-active {
  color: var(--el-color-primary);
  background: var(--bg-soft);
}
@media (max-width: 768px) {
  .file-upload-label {
    display: none;
  }
}
</style>
