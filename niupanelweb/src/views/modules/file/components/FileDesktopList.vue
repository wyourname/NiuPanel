<template>
  <div v-loading="loading" class="h-full min-h-0 flex-1 overflow-hidden">
    <div class="file-list-scroll h-full min-h-0 overflow-auto custom-scrollbar">
      <div
        v-if="items.length === 0 && !loading"
        class="h-full min-h-[280px] flex-col text-muted flex-center"
      >
        <div
          class="mb-2 h-14 w-14 rounded-md border border-light bg-soft/50 text-muted/40 flex-center"
        >
          <div :class="emptyStateIcon" class="text-[26px]"></div>
        </div>
        <div class="text-[13px] font-black">
          {{ searchQuery ? "没有匹配结果" : "当前目录为空" }}
        </div>
      </div>

      <div v-else-if="viewMode === 'detail'" class="file-detail-list">
        <div
          class="file-detail-header file-detail-grid sticky top-0 z-10 items-center border-b border-light bg-subtle"
        >
          <button
            type="button"
            class="file-sort-header"
            :aria-pressed="sortMode === 'name'"
            aria-label="按名称排序"
            @click="sortValue = 'name'"
          >
            名称<span
              :class="sortMode === 'name' ? 'i-ep-arrow-up' : 'i-ep-d-caret'"
              aria-hidden="true"
            />
          </button>
          <button
            type="button"
            class="file-sort-header file-type-column"
            :aria-pressed="sortMode === 'type'"
            aria-label="按类型排序"
            @click="sortValue = 'type'"
          >
            类型<span
              :class="sortMode === 'type' ? 'i-ep-arrow-up' : 'i-ep-d-caret'"
              aria-hidden="true"
            />
          </button>
          <button
            type="button"
            class="file-sort-header is-numeric"
            :aria-pressed="sortMode === 'size'"
            aria-label="按大小排序"
            @click="sortValue = 'size'"
          >
            大小<span
              :class="sortMode === 'size' ? 'i-ep-arrow-down' : 'i-ep-d-caret'"
              aria-hidden="true"
            />
          </button>
          <button
            type="button"
            class="file-sort-header is-numeric"
            :aria-pressed="sortMode.startsWith('mtime-')"
            aria-label="按修改时间排序"
            :title="timeSortTitle"
            @click="sortValue = toggleModifiedTimeSort(sortValue)"
          >
            修改时间
            <span :class="timeSortIcon" aria-hidden="true"></span>
          </button>
          <FileSortMenu v-model:sort-mode="sortValue" />
        </div>

        <div>
          <div
            v-for="row in items"
            :key="row.path"
            class="file-detail-row file-detail-grid group relative cursor-pointer items-center border-b border-light transition-colors"
            :class="rowClass(row)"
            draggable="true"
            @click="handleRowClick(row, $event)"
            @contextmenu.prevent="emit('context-menu', row, $event)"
            @dblclick="handleRowDoubleClick(row)"
            @dragend="emit('item-drag-end')"
            @dragstart="emit('item-drag-start', row, $event)"
          >
            <div class="min-w-0 pr-4">
              <div class="flex min-w-0 items-center gap-2.5">
                <button
                  type="button"
                  class="file-selection-button h-8 w-8 shrink-0 cursor-pointer rounded flex-center transition-colors"
                  title="选择"
                  :aria-label="`${isSelected(row) ? '取消选择' : '选择'} ${row.name}`"
                  :aria-pressed="isSelected(row)"
                  @click.stop="emit('toggle-selection', row)"
                >
                  <span
                    class="file-checkbox"
                    :class="{ 'is-checked': isSelected(row) }"
                    ><span v-if="isSelected(row)" class="i-ep-check text-xs"
                  /></span>
                </button>
                <div
                  class="h-8 w-8 shrink-0 rounded-md flex-center"
                  :class="getFileIconBgClass(row)"
                >
                  <div :class="getFileIconClass(row)" class="text-[16px]"></div>
                </div>
                <button
                  type="button"
                  class="file-name-button min-w-0 truncate text-sm font-medium leading-5 text-default"
                  :aria-label="`${row.is_dir ? '打开目录' : '打开文件'} ${row.name}`"
                  @click.stop="emit('item-click', row)"
                >
                  {{ row.name }}
                </button>
              </div>
            </div>

            <div class="file-type-column text-xs text-secondary">
              {{ getFileTypeLabel(row) }}
            </div>

            <div class="text-right text-xs tabular-nums text-muted">
              {{ row.is_dir ? "-" : formatFileSize(row.size) }}
            </div>

            <div class="text-right text-xs tabular-nums text-muted">
              {{ row.mtime ? formatFullFileDate(row.mtime) : "-" }}
            </div>

            <div class="flex justify-end" @click.stop>
              <el-dropdown
                trigger="click"
                @command="handleCommand($event, row)"
              >
                <button
                  type="button"
                  class="h-8 w-8 cursor-pointer rounded-md text-muted flex-center transition-colors hover:bg-soft hover:text-default"
                  title="更多"
                  :aria-label="`文件操作：${row.name}`"
                >
                  <div class="i-ep-more-filled text-[13px]"></div>
                </button>
                <template #dropdown>
                  <el-dropdown-menu class="modern-dropdown">
                    <el-dropdown-item
                      v-if="!row.is_dir && isEditableFile(row.name)"
                      command="edit"
                    >
                      <div class="i-ep-edit mr-2"></div>
                      编辑
                    </el-dropdown-item>
                    <el-dropdown-item
                      v-if="!row.is_dir && isImageFile(row.name)"
                      command="preview"
                    >
                      <div class="i-ep-picture mr-2"></div>
                      预览
                    </el-dropdown-item>
                    <el-dropdown-item v-if="!row.is_dir" command="download">
                      <div class="i-ep-download mr-2"></div>
                      下载
                    </el-dropdown-item>
                    <el-dropdown-item
                      v-if="!row.is_dir && isArchiveFile(row.name)"
                      command="extract"
                    >
                      <div class="i-ep-box mr-2"></div>
                      解压
                    </el-dropdown-item>
                    <el-dropdown-item divided command="rename">
                      <div class="i-ep-edit-pen mr-2"></div>
                      重命名
                    </el-dropdown-item>
                    <el-dropdown-item command="move">
                      <div class="i-ep-position mr-2"></div>
                      移动
                    </el-dropdown-item>
                    <el-dropdown-item command="copy">
                      <div class="i-ep-copy-document mr-2"></div>
                      复制
                    </el-dropdown-item>
                    <el-dropdown-item command="cut">
                      <div class="i-ep-scissor mr-2"></div>
                      剪切
                    </el-dropdown-item>
                    <el-dropdown-item
                      divided
                      command="delete"
                      class="!text-rose-500"
                    >
                      <div class="i-ep-delete mr-2"></div>
                      删除
                    </el-dropdown-item>
                  </el-dropdown-menu>
                </template>
              </el-dropdown>
            </div>
          </div>
        </div>
      </div>

      <div
        v-else
        class="file-grid-list grid grid-cols-[repeat(auto-fill,minmax(146px,1fr))] gap-3 p-4"
      >
        <div
          v-for="row in items"
          :key="row.path"
          class="group relative min-h-[108px] cursor-pointer rounded-md border p-3 transition-colors"
          role="button"
          tabindex="0"
          :aria-label="`${row.is_dir ? '打开目录' : '打开文件'} ${row.name}`"
          @keydown.enter.prevent="emit('item-click', row)"
          @keydown.space.prevent="emit('toggle-selection', row)"
          :class="rowClass(row)"
          draggable="true"
          @click="handleRowClick(row, $event)"
          @contextmenu.prevent="emit('context-menu', row, $event)"
          @dblclick="handleRowDoubleClick(row)"
          @dragend="emit('item-drag-end')"
          @dragstart="emit('item-drag-start', row, $event)"
        >
          <div class="relative flex h-10 items-center justify-center">
            <div
              class="h-10 w-10 rounded-md flex-center"
              :class="getFileIconBgClass(row)"
            >
              <div :class="getFileIconClass(row)" class="text-[20px]"></div>
            </div>
          </div>

          <div class="mt-2 min-w-0 text-center">
            <div
              class="line-clamp-2 min-h-9 break-all text-center text-sm font-medium leading-5 text-default"
            >
              {{ row.name }}
            </div>
            <div
              class="mt-1 flex min-w-0 items-center justify-center gap-1.5 text-center text-xs text-muted"
            >
              <span>{{ getFileTypeLabel(row) }}</span>
              <span class="text-muted/45">·</span>
              <span>{{ row.is_dir ? "-" : formatFileSize(row.size) }}</span>
            </div>
          </div>
        </div>
      </div>
    </div>
  </div>
</template>

<script setup lang="ts">
import { computed, onUnmounted } from "vue";
import { formatFileSize } from "../../../../utils/format";
import type { FileItem } from "../../../../composables/useFileOperations";
import {
  formatFullFileDate,
  getFileIconBgClass,
  getFileIconClass,
  getFileTypeLabel,
  isArchiveFile,
  isEditableFile,
  isImageFile,
} from "../utils/fileDisplay";
import { toggleModifiedTimeSort, type FileSortMode } from "../utils/fileSort";
import FileSortMenu from "./FileSortMenu.vue";
import { isFileCommand, type FileCommand } from "../utils/fileActions";

type FileViewMode = "detail" | "grid";

const props = defineProps<{
  items: FileItem[];
  loading: boolean;
  searchQuery: string;
  selectedPaths: string[];
  sortMode: FileSortMode;
  viewMode: FileViewMode;
}>();

const emit = defineEmits<{
  (event: "command", command: FileCommand, row: FileItem): void;
  (event: "context-menu", row: FileItem, mouseEvent: MouseEvent): void;
  (event: "item-drag-end"): void;
  (event: "item-drag-start", row: FileItem, dragEvent: DragEvent): void;
  (event: "item-click", row: FileItem): void;
  (event: "update:sortMode", value: FileSortMode): void;
  (event: "toggle-selection", row: FileItem): void;
}>();

const sortValue = computed({
  get: () => props.sortMode,
  set: (value: FileSortMode) => emit("update:sortMode", value),
});

let clickTimer: ReturnType<typeof setTimeout> | null = null;

const emptyStateIcon = computed(() =>
  props.searchQuery ? "i-ep-search" : "i-ep-folder-opened",
);

const timeSortIcon = computed(() => {
  if (props.sortMode === "mtime-asc") return "i-ep-arrow-up";
  if (props.sortMode === "mtime-desc") return "i-ep-arrow-down";
  return "i-ep-d-caret";
});

const timeSortTitle = computed(() => {
  if (props.sortMode === "mtime-desc")
    return "当前最新优先，点击切换为最早优先";
  if (props.sortMode === "mtime-asc") return "当前最早优先，点击切换为最新优先";
  return "按修改时间排序（最新优先）";
});

const isSelected = (row: FileItem) => props.selectedPaths.includes(row.path);

const rowClass = (row: FileItem) =>
  isSelected(row)
    ? "border-primary/20 bg-soft/70"
    : "border-light/70 bg-card hover:bg-soft/35";

const handleRowClick = (row: FileItem, event: MouseEvent) => {
  if (clickTimer) clearTimeout(clickTimer);
  const additive = event.ctrlKey || event.metaKey;

  if (additive) {
    emit("toggle-selection", row);
    return;
  }

  clickTimer = setTimeout(() => {
    emit("item-click", row);
  }, 160);
};

const handleRowDoubleClick = (row: FileItem) => {
  if (clickTimer) clearTimeout(clickTimer);
  clickTimer = null;
  emit("item-click", row);
};

const handleCommand = (command: unknown, row: FileItem) => {
  if (isFileCommand(command)) emit("command", command, row);
};

onUnmounted(() => {
  if (clickTimer) clearTimeout(clickTimer);
});
</script>

<style scoped>
.file-sort-header {
  display: inline-flex;
  align-items: center;
  gap: 4px;
  justify-self: start;
  min-height: 32px;
  min-width: 0;
  padding: 0;
  border: 0;
  background: transparent;
  color: var(--text-secondary);
  font: inherit;
  cursor: pointer;
}
.file-sort-header.is-numeric {
  justify-self: end;
}
.file-sort-header[aria-pressed="true"] {
  color: var(--el-color-primary);
  font-weight: 600;
}
.file-sort-header:hover {
  color: var(--text-default);
}
.file-sort-header:focus-visible {
  outline: 2px solid var(--el-color-primary);
  outline-offset: -2px;
  border-radius: 4px;
}

.file-list-scroll {
  container-type: inline-size;
}
.file-detail-grid {
  display: grid;
  grid-template-columns: minmax(180px, 1fr) 90px 96px 152px 36px;
  column-gap: 12px;
  padding-inline: 16px;
}
.file-detail-header {
  min-height: 36px;
  font-size: 12px;
  font-weight: 500;
  color: var(--text-secondary);
}
.file-detail-row {
  min-height: 46px;
}
.file-selection-button {
  background: transparent;
}
.file-checkbox {
  display: inline-flex;
  width: 16px;
  height: 16px;
  align-items: center;
  justify-content: center;
  border: 1px solid var(--text-secondary);
  border-radius: 3px;
}
.file-checkbox.is-checked {
  border-color: var(--el-color-primary);
  background: var(--button-primary-bg);
  color: var(--button-primary-text);
}
.file-name-button {
  border: 0;
  background: transparent;
  padding: 0;
  text-align: left;
  cursor: pointer;
}
@container (max-width: 700px) {
  .file-detail-grid {
    grid-template-columns: minmax(160px, 1fr) 80px 140px 32px;
    column-gap: 8px;
    padding-inline: 12px;
  }
  .file-type-column {
    display: none;
  }
}
@container (max-width: 480px) {
  .file-detail-grid {
    grid-template-columns: minmax(120px, 1fr) 64px 32px;
  }
  .file-detail-header > :nth-child(4),
  .file-detail-row > :nth-child(4) {
    display: none;
  }
}
</style>
