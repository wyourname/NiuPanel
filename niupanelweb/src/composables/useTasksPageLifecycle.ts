import { useRoute, useRouter } from "vue-router";
import {
  onMounted,
  onActivated,
  watch,
  onUnmounted,
  type ComputedRef,
  type Ref,
} from "vue";
import { useTaskStore } from "../stores/tasks";
import type { TaskDetailTab, TaskLogViewerRef } from "./taskPageTypes";
import { useTaskDetailLifecycle } from "./useTaskDetailLifecycle";
import { useTaskListLifecycle } from "./useTaskListLifecycle";
import type { Task } from "@/types";

type UseTasksPageLifecycleOptions = {
  activeDetailTab: Ref<TaskDetailTab>;
  closeLogStream: () => void;
  connectLogStream: () => void;
  currentTask: ComputedRef<Task | undefined>;
  fetchRunTimeline: (id?: number, reload?: boolean) => unknown;
  loadScriptContent: () => unknown;
  logSearchQuery: Ref<string>;
  logViewRef: Ref<TaskLogViewerRef | null>;
  logVisible: Ref<boolean>;
  openQuickCreate: () => void;
  resetLogArtifacts: () => void;
  searchQuery: Ref<string>;
  selectedHistoryRunId: Ref<number | null>;
  selectedIds: Ref<number[]>;
  selectionMode: Ref<boolean>;
  statusFilter: Ref<string>;
  taskStore: ReturnType<typeof useTaskStore>;
};

export function useTasksPageLifecycle({
  activeDetailTab,
  closeLogStream,
  connectLogStream,
  currentTask,
  fetchRunTimeline,
  loadScriptContent,
  logSearchQuery,
  logViewRef,
  logVisible,
  openQuickCreate,
  resetLogArtifacts,
  searchQuery,
  selectedHistoryRunId,
  selectedIds,
  selectionMode,
  statusFilter,
  taskStore,
}: UseTasksPageLifecycleOptions) {
  const route = useRoute();
  const router = useRouter();
  const applyRouteAction = () => {
    if (route.name !== "tasks" || route.query.action !== "import") return;
    openQuickCreate();
    const { action, ...query } = route.query;
    void router.replace({ query });
  };
  onActivated(applyRouteAction);
  watch(() => route.fullPath, applyRouteAction);

  useTaskListLifecycle({
    searchQuery,
    selectedIds,
    selectionMode,
    statusFilter,
    taskStore,
  });

  useTaskDetailLifecycle({
    activeDetailTab,
    closeLogStream,
    connectLogStream,
    currentTask,
    fetchRunTimeline,
    loadScriptContent,
    logSearchQuery,
    logViewRef,
    logVisible,
    resetLogArtifacts,
    selectedHistoryRunId,
  });

  onMounted(() => {
    void taskStore.init(
      searchQuery.value,
      statusFilter.value === "all" ? undefined : statusFilter.value,
    );
    applyRouteAction();
  });

  onUnmounted(() => {
    closeLogStream();
    taskStore.stopStatusStream();
  });
}
