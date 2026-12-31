<template>
  <div class="script-step flex flex-col gap-4">
    <div class="task-script-source-tabs segmented-tabs grid w-full">
      <button
        v-for="mode in availableSourceModes"
        :key="mode"
        :aria-pressed="scriptSourceMode === mode"
        type="button"
        class="segmented-tabs__item cursor-pointer"
        :class="{ 'is-active': scriptSourceMode === mode }"
        @click="emit('update:scriptSourceMode', mode)"
      >
        <div
          class="text-sm shrink-0"
          :class="[
            { 'i-ep-upload-filled': mode === 'upload' },
            { 'i-ep-link': mode === 'url' },
            { 'i-ep-folder': mode === 'file' },
            { 'i-ep-edit': mode === 'command' },
          ]"
        />
        <span class="truncate">{{ scriptSourceModeLabels[mode] }}</span>
      </button>
    </div>

    <div class="min-w-0">
      <div v-if="scriptSourceMode === 'url'" class="space-y-3">
        <label :for="`${sourceId}-url`" class="composer-field-label block"
          >脚本 URL</label
        >
        <el-input
          :id="`${sourceId}-url`"
          :model-value="scriptUrl"
          type="url"
          inputmode="url"
          autocomplete="off"
          :spellcheck="false"
          :aria-invalid="!!urlError"
          :aria-describedby="`${sourceId}-url-help${urlError ? ` ${sourceId}-url-error` : ''}`"
          placeholder="https://example.com/script.py"
          class="modern-input"
          @update:model-value="emit('update:scriptUrl', String($event))"
        />
        <div
          :id="`${sourceId}-url-help`"
          class="rounded-md border border-light bg-subtle/60 px-3.5 py-2.5 text-xs leading-relaxed text-secondary"
        >
          使用 HTTP / HTTPS 脚本直链，支持 .py、.js、.ts、.sh，最大
          <span class="whitespace-nowrap font-medium text-default">10 MB</span>。
        </div>
        <p
          v-if="urlError"
          :id="`${sourceId}-url-error`"
          class="danger-subtle rounded-md px-3 py-2.5 text-xs leading-relaxed"
          role="alert"
        >
          {{ urlError }}
        </p>
      </div>

      <div v-else-if="scriptSourceMode === 'command'" class="space-y-2.5">
        <span class="composer-field-label block">执行命令</span>
        <el-input
          :model-value="command"
          aria-label="执行命令"
          type="textarea"
          :rows="6"
          placeholder="请输入执行命令，例如：python main.py"
          class="modern-input font-mono !text-xs"
          @update:model-value="emit('update:command', String($event))"
        />
        <p class="text-xs leading-relaxed text-muted">
          将使用下方选定的运行环境直接执行该命令。
        </p>
      </div>

      <div
        v-else-if="scriptSourceMode === 'file'"
        class="flex flex-col overflow-hidden rounded-md border border-light bg-card"
      >
        <div
          class="flex items-center gap-2.5 border-b border-light bg-subtle/60 px-3 py-1.5"
        >
          <div class="i-ep-search shrink-0 text-sm text-muted"></div>

          <div
            v-if="path && !searchQuery"
            class="flex h-8 min-w-0 flex-1 items-center"
            @click="emit('update:searchQuery', '')"
          >
            <span
              class="mr-2 cursor-pointer truncate font-mono text-xs text-primary transition-opacity hover:opacity-80"
            >
              {{ path }}
            </span>
            <div
              class="i-ep-close shrink-0 cursor-pointer p-0.5 text-muted hover:text-rose-500"
              @click.stop="emit('update:path', '')"
            ></div>
          </div>

          <el-input
            v-else
            :model-value="searchQuery"
            placeholder="搜索您的脚本文件..."
            clearable
            class="no-prefix-icon modern-input flex-1 text-sm [&_.el-input__wrapper]:!bg-transparent [&_.el-input__wrapper]:!shadow-none"
            @update:model-value="emit('update:searchQuery', String($event))"
          />
        </div>

        <div
          class="flex items-center gap-1 overflow-x-auto border-b border-light bg-subtle/30 px-3 py-2 text-[11px]"
        >
          <div
            class="i-ep-house shrink-0 cursor-pointer text-muted transition-colors hover:text-primary"
            @click="emit('navigate', '')"
          ></div>
          <template v-for="(part, index) in pathParts" :key="index">
            <span class="mx-1 text-muted/40">/</span>
            <span
              v-if="index < pathParts.length - 1"
              class="cursor-pointer whitespace-nowrap text-primary hover:underline"
              @click="emit('navigate', pathParts.slice(0, index + 1).join('/'))"
            >
              {{ part }}
            </span>
            <span
              v-else
              class="truncate whitespace-nowrap font-semibold text-default"
            >
              {{ part }}
            </span>
          </template>
        </div>

        <div
          class="task-script-file-list overflow-y-auto p-2 custom-scrollbar"
          v-loading="browserLoading"
        >
          <div
            v-if="currentPath"
            class="mb-1 flex cursor-pointer items-center gap-2.5 rounded-md px-3 py-2 text-muted transition-colors hover:bg-hover hover:text-default"
            @click="emit('navigate-up')"
          >
            <div class="i-ep-folder text-lg text-yellow-500/70"></div>
            <span class="text-xs font-semibold">返回上级</span>
          </div>

          <div
            v-if="browserItems.length === 0 && !browserLoading"
            class="flex h-full min-h-[180px] flex-col items-center justify-center text-muted"
          >
            <div class="i-ep-folder-opened mb-2.5 text-4xl opacity-25"></div>
            <span class="text-xs font-medium opacity-70">
              {{ searchQuery ? "未找到搜索结果" : "空目录" }}
            </span>
          </div>

          <div
            v-for="item in browserItems"
            :key="item.path"
            class="mb-1 flex cursor-pointer items-center gap-2.5 rounded-md border border-transparent px-3 py-2 transition-colors hover:bg-hover"
            :class="{
              'border-primary/25 bg-subtle/60':
                path === item.path ||
                (item.is_dir && path?.startsWith(item.path + '/')),
            }"
            @click="emit('browser-item-click', item)"
          >
            <div
              class="shrink-0 text-lg"
              :class="
                item.is_dir
                  ? 'i-ep-folder text-yellow-500'
                  : 'i-ep-document text-blue-500/80'
              "
            ></div>
            <div class="min-w-0 flex-1">
              <div
                class="truncate text-xs font-medium text-default"
                :class="{
                  'font-semibold text-primary': path === item.path,
                }"
              >
                <span
                  v-if="searchQuery && item.path.includes('/')"
                  class="font-normal opacity-50"
                >
                  {{ item.path.substring(0, item.path.lastIndexOf("/")) }}/
                </span>
                <span>{{ item.name }}</span>
              </div>
            </div>
            <div
              v-if="path === item.path"
              class="i-ep-circle-check-filled shrink-0 text-lg text-primary"
            ></div>
          </div>
        </div>
      </div>

      <div v-else class="space-y-3">
        <el-upload
          drag
          action=""
          :auto-upload="false"
          :on-change="handleUploadChange"
          :show-file-list="false"
          class="w-full [&_.el-upload-dragger]:!rounded-md [&_.el-upload-dragger]:!border [&_.el-upload-dragger]:!border-dashed [&_.el-upload-dragger]:!border-base [&_.el-upload-dragger]:!bg-subtle/40 [&_.el-upload-dragger]:!p-0 [&_.el-upload-dragger]:transition-colors hover:[&_.el-upload-dragger]:!border-primary/50"
        >
          <div class="flex min-h-[156px] flex-col items-center justify-center px-4 py-6">
            <div class="accent-subtle mb-3 h-10 w-10 rounded-md flex-center">
              <div class="i-ep-upload-filled text-lg"></div>
            </div>
            <div class="mb-1 text-sm font-semibold text-default">
              点击或拖拽脚本上传
            </div>
            <div class="text-xs text-muted">.py · .js · .ts · .sh</div>
          </div>
        </el-upload>

        <div
          v-if="uploadedFile"
          class="flex items-center justify-between gap-2 rounded-md border border-light bg-subtle/60 px-3 py-2.5"
        >
          <div class="flex min-w-0 items-center gap-2.5 overflow-hidden">
            <div class="accent-subtle h-8 w-8 shrink-0 rounded-md flex-center">
              <div class="i-ep-document text-base"></div>
            </div>
            <span class="truncate font-mono text-xs font-medium text-default">
              {{ uploadedFile.name }}
            </span>
          </div>
          <button
            type="button"
            class="shrink-0 rounded-md p-1.5 text-muted transition-colors hover:bg-rose-500/10 hover:text-rose-500"
            title="移除文件"
            aria-label="移除已上传文件"
            @click.stop="emit('clear-uploaded-file')"
          >
            <div class="i-ep-close text-sm"></div>
          </button>
        </div>
      </div>
    </div>
  </div>
</template>

<script setup lang="ts">
import { computed, useId } from "vue";
import type { UploadFile } from "element-plus";
import type { TaskWizardBrowserItem } from "../../composables/useTaskWizardFileBrowser";
import type { TaskWizardScriptSourceMode } from "../../composables/taskWizardHelpers";

const scriptSourceModes: TaskWizardScriptSourceMode[] = [
  "upload",
  "url",
  "file",
  "command",
];

const scriptSourceModeLabels: Record<TaskWizardScriptSourceMode, string> = {
  upload: "上传脚本",
  url: "URL 导入",
  file: "选择文件",
  command: "输入命令",
};

const props = defineProps<{
  allowUrl: boolean;
  scriptUrl: string;
  urlError: string;
  browserItems: TaskWizardBrowserItem[];
  browserLoading: boolean;
  command: string;
  currentPath: string;
  path: string;
  pathParts: string[];
  scriptSourceMode: TaskWizardScriptSourceMode;
  searchQuery: string;
  uploadedFile: File | null;
}>();

const sourceId = useId();
const availableSourceModes = computed(() =>
  scriptSourceModes.filter((mode) => props.allowUrl || mode !== "url"),
);

const emit = defineEmits<{
  (event: "browser-item-click", item: TaskWizardBrowserItem): void;
  (event: "clear-uploaded-file"): void;
  (event: "navigate", path: string): void;
  (event: "navigate-up"): void;
  (event: "script-upload", file: UploadFile): void;
  (event: "update:command", value: string): void;
  (event: "update:scriptUrl", value: string): void;
  (event: "update:path", value: string): void;
  (event: "update:scriptSourceMode", value: TaskWizardScriptSourceMode): void;
  (event: "update:searchQuery", value: string): void;
}>();

const handleUploadChange = (file: UploadFile) => {
  emit("script-upload", file);
};
</script>

<style scoped>
.script-step {
  container-type: inline-size;
}
.composer-field-label {
  font-size: 12px;
  font-weight: 600;
  line-height: 1.4;
  color: var(--text-secondary);
}
.task-script-source-tabs {
  grid-template-columns: repeat(3, minmax(0, 1fr));
}
.task-script-source-tabs:has(> :nth-child(4)) {
  grid-template-columns: repeat(4, minmax(0, 1fr));
}
@container (max-width: 440px) {
  .task-script-source-tabs:has(> :nth-child(4)) {
    grid-template-columns: repeat(2, minmax(0, 1fr));
  }
}

.task-script-file-list {
  height: 240px;
  min-height: 200px;
  max-height: 260px;
}
</style>
