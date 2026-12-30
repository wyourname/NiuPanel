import { computed, ref } from "vue";
import { useAppStore } from "../stores/app";
import { useTaskStore } from "../stores/tasks";
import { useTaskDialogBackActions } from "./useTaskDialogBackActions";
import type { Task } from "@/types";
import { useWorkspaceStore } from "@/stores/workspace";
import type { TaskCreateWindowOptions } from "@/types/workspace";

type UseTaskDialogStateOptions = {
  appStore: ReturnType<typeof useAppStore>;
  taskStore: ReturnType<typeof useTaskStore>;
};

export function useTaskDialogState({
  appStore,
  taskStore,
}: UseTaskDialogStateOptions) {
  const workspace = useWorkspaceStore();
  const logVisible = ref(false);
  const currentLogTaskId = ref<number | null>(null);
  const shareVisible = ref(false);
  const tasksToShare = ref<Task[]>([]);
  const variableEditorVisible = ref(false);
  const currentTaskForVariables = ref<number | null>(null);

  const currentLogTask = computed(() => {
    return taskStore.tasks.find((task) => task.id === currentLogTaskId.value);
  });

  useTaskDialogBackActions({
    appStore,
    logVisible,
    shareVisible,
    variableEditorVisible,
  });

  const openCreate = (options: TaskCreateWindowOptions = {}) =>
    workspace.openTaskCreateWindow(options);
  const openEdit = (task: Task) => workspace.openTaskEditorWindow(task, "edit");

  const openLogs = (task: Task) => {
    currentLogTaskId.value = task.id;
    logVisible.value = true;
  };

  const openVariableEditor = (taskId: number) => {
    currentTaskForVariables.value = taskId;
    variableEditorVisible.value = true;
  };

  const handleVariableEditSuccess = () => {
    variableEditorVisible.value = false;
    taskStore.refreshTasks(true);
  };

  const openShare = (task: Task) => {
    tasksToShare.value = [task];
    shareVisible.value = true;
  };

  return {
    currentLogTask,
    currentTaskForVariables,
    handleVariableEditSuccess,
    logVisible,
    openCreate,
    openEdit,
    openLogs,
    openShare,
    openVariableEditor,
    shareVisible,
    tasksToShare,
    variableEditorVisible,
  };
}
