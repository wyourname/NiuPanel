import {
  computed,
  nextTick,
  onMounted,
  onUnmounted,
  reactive,
  ref,
  watch,
  type ComputedRef,
  type Ref,
} from "vue";
import { ElMessage, ElMessageBox } from "element-plus";
import { useAppStore } from "../stores/app";
import { useMobileBackCloseAction } from "./useMobileBackCloseAction";
import { useTaskScriptEditorConfig } from "./useTaskScriptEditorConfig";
import {
  isTaskScriptFileMode,
  readTaskScriptContent,
  writeTaskScriptContent,
} from "../utils/taskScriptContent";
import type { TaskScriptEditorRef } from "./taskPageTypes";
import type { Task } from "@/types";

type UseTaskScriptWorkspaceOptions = {
  currentScriptTask: Ref<Task | null>;
  currentTask: ComputedRef<Task | undefined>;
  isFileMode: Ref<boolean>;
  saveMobileScript: () => Promise<void>;
  scriptEditorContent: Ref<string>;
  scriptEditorVisible: Ref<boolean>;
};

export function useTaskScriptWorkspace({
  currentScriptTask,
  currentTask,
  isFileMode,
  saveMobileScript,
  scriptEditorContent,
  scriptEditorVisible,
}: UseTaskScriptWorkspaceOptions) {
  const appStore = useAppStore();

  const scriptContent = ref("");
  const scriptLoading = ref(false);
  const scriptSaving = ref(false);
  const scriptEditorInstance = ref<TaskScriptEditorRef | null>(null);
  const editorWordWrap = ref(true);
  const scriptEditorReady = ref(false);
  const originalScriptContent = ref("");
  const savedDesktopContent = ref("");
  const loadedScriptTaskId = ref<number | null>(null);
  const drafts = reactive(
    new Map<number, { content: string; saved: string }>(),
  );
  const rememberDraft = () => {
    if (loadedScriptTaskId.value !== null)
      drafts.set(loadedScriptTaskId.value, {
        content: scriptContent.value,
        saved: savedDesktopContent.value,
      });
  };
  const beforeUnload = (event: BeforeUnloadEvent) => {
    if (
      scriptContent.value !== savedDesktopContent.value ||
      [...drafts].some(
        ([id, draft]) =>
          id !== loadedScriptTaskId.value && draft.content !== draft.saved,
      ) ||
      isScriptModified.value
    )
      event.preventDefault();
  };
  onMounted(() => window.addEventListener("beforeunload", beforeUnload));
  onUnmounted(() => window.removeEventListener("beforeunload", beforeUnload));

  const {
    dialogEditorLanguage,
    dialogEditorOptions,
    scriptEditorOptions,
    scriptLanguage,
  } = useTaskScriptEditorConfig({
    currentScriptTask,
    currentTask,
    editorWordWrap,
    isFileMode,
  });

  const isScriptModified = computed(
    () =>
      scriptEditorVisible.value &&
      originalScriptContent.value !== scriptEditorContent.value,
  );

  const onScriptDrawerOpened = () => {
    nextTick(() => {
      setTimeout(() => {
        scriptEditorReady.value = true;
      }, 100);
    });
  };

  const resetScriptEditorReady = () => {
    scriptEditorReady.value = false;
  };

  const closeScriptEditor = async () => {
    if (isScriptModified.value) {
      try {
        await ElMessageBox.confirm("脚本已修改，是否保存？", "提示", {
          confirmButtonText: "保存",
          cancelButtonText: "不保存",
          distinguishCancelAndClose: true,
          type: "warning",
        });
        await saveMobileScript();
      } catch (action) {
        if (action !== "cancel") return;
      }
    }
    scriptEditorVisible.value = false;
  };

  useMobileBackCloseAction({
    appStore,
    visible: scriptEditorVisible,
    close: async () => {
      await closeScriptEditor();
      return !scriptEditorVisible.value;
    },
  });

  watch(scriptEditorVisible, (visible) => {
    if (visible) {
      originalScriptContent.value = scriptEditorContent.value;
    } else {
      originalScriptContent.value = "";
    }
  });

  const toggleEditorWordWrap = () => {
    editorWordWrap.value = !editorWordWrap.value;
    scriptEditorInstance.value?.updateOptions?.({
      wordWrap: editorWordWrap.value ? "on" : "off",
    });
  };

  const handleScriptEditorMount = (editor: TaskScriptEditorRef) => {
    scriptEditorInstance.value = editor;
  };

  let loadVersion = 0;
  const loadScriptContent = async () => {
    const version = ++loadVersion;
    const task = currentTask.value;
    if (!task) return;
    rememberDraft();
    isFileMode.value = isTaskScriptFileMode(task);
    const cached = drafts.get(task.id);
    if (cached) {
      scriptLoading.value = false;
      loadedScriptTaskId.value = task.id;
      scriptContent.value = cached.content;
      savedDesktopContent.value = cached.saved;
      return;
    }
    scriptLoading.value = true;
    try {
      const content = await readTaskScriptContent(task);
      drafts.set(task.id, { content, saved: content });
      if (version !== loadVersion || currentTask.value?.id !== task.id) return;
      loadedScriptTaskId.value = task.id;
      scriptContent.value = content;
      savedDesktopContent.value = content;
    } catch {
      if (version !== loadVersion) return;
      loadedScriptTaskId.value = null;
      scriptContent.value = "";
      savedDesktopContent.value = "";
    } finally {
      if (version === loadVersion) scriptLoading.value = false;
    }
  };

  const saveScriptContent = async () => {
    const task = currentTask.value;
    if (!task || loadedScriptTaskId.value !== task.id) return;
    const source = scriptContent.value;
    const content = source.replace(/\r\n/g, "\n");
    const fileMode = isTaskScriptFileMode(task);
    scriptSaving.value = true;
    try {
      await writeTaskScriptContent(task, content, fileMode);
      drafts.set(task.id, {
        content:
          loadedScriptTaskId.value === task.id
            ? scriptContent.value
            : (drafts.get(task.id)?.content ?? content),
        saved: content,
      });
      if (loadedScriptTaskId.value === task.id) {
        if (scriptContent.value === source) scriptContent.value = content;
        savedDesktopContent.value = content;
      }
      ElMessage.success("保存成功");
    } finally {
      scriptSaving.value = false;
    }
  };

  return {
    dialogEditorLanguage,
    dialogEditorOptions,
    editorWordWrap,
    handleScriptEditorMount,
    loadScriptContent,
    onScriptDrawerOpened,
    resetScriptEditorReady,
    saveScriptContent,
    scriptContent,
    scriptEditorInstance,
    scriptEditorOptions,
    scriptEditorReady,
    scriptLanguage,
    scriptLoading,
    scriptSaving,
    closeScriptEditor,
    toggleEditorWordWrap,
  };
}
