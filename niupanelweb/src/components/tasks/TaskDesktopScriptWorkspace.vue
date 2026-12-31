<template>
  <div
    class="full flex min-h-0 flex-col overflow-hidden bg-[var(--editor-bg)]"
    v-loading="loading"
  >
    <div
      class="flex h-10 shrink-0 items-center justify-between gap-3 border-b border-light bg-[var(--editor-toolbar-bg)] px-3"
    >
      <code
        class="min-w-0 truncate text-xs text-secondary"
        :title="editorMeta"
        >{{ editorMeta || "执行命令" }}</code
      >

      <div class="flex shrink-0 items-center gap-2">
        <el-button
          type="primary"
          size="small"
          class="!h-7 !rounded-lg !px-3 !text-[12px] font-bold"
          :disabled="loading"
          :loading="saving"
          @click="emit('save')"
        >
          <div class="i-ep-check mr-1 text-xs"></div>
          保存
        </el-button>
      </div>
    </div>

    <div class="min-h-0 flex-1 overflow-hidden bg-[var(--editor-bg)]">
      <VueMonacoEditor
        :key="'editor-' + language"
        v-model:value="contentValue"
        :theme="app.isDark ? 'vs-dark' : 'vs'"
        :language="language"
        :options="options"
        class="h-full w-full"
        @mount="emit('editor-mount', $event)"
      />
    </div>
  </div>
</template>

<script setup lang="ts">
import { useAppStore } from "@/stores/app";
import { computed } from "vue";
import type { Task } from "@/types";
import { createAsyncMonacoEditor } from "@/utils/monaco";
import type {
  TaskEditorOptions,
  TaskScriptEditorRef,
} from "../../composables/taskPageTypes";

const VueMonacoEditor = createAsyncMonacoEditor();
const app = useAppStore();

const props = defineProps<{
  content: string;
  language: string;
  loading: boolean;
  options: TaskEditorOptions;
  saving: boolean;
  task?: Task | null;
}>();

const emit = defineEmits<{
  (event: "editor-mount", editor: TaskScriptEditorRef): void;
  (event: "save"): void;
  (event: "update:content", content: string): void;
}>();

const contentValue = computed({
  get: () => props.content,
  set: (value: string) => emit("update:content", value),
});

const editorMeta = computed(() => {
  const path = props.task?.path?.trim();
  if (path) return path;
  return props.task?.env_type || "";
});
</script>
