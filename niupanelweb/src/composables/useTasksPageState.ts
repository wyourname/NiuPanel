import { useRoute, useRouter } from "vue-router";
import { computed, ref, watch } from "vue";
import { useHaptics } from "./useHaptics";
import { useTaskStore } from "../stores/tasks";
import type { TaskDetailTab } from "./taskPageTypes";
import type { Task } from "@/types";

export function useTasksPageState(taskStore: ReturnType<typeof useTaskStore>) {
  const haptics = useHaptics();
  const route = useRoute();
  const router = useRouter();

  const selectedTaskId = ref<number | null>(null);
  const activeDetailTab = ref<TaskDetailTab>("log");
  const searchQuery = ref("");
  const statusFilter = ref("all");
  watch(
    () => route.fullPath,
    () => {
      if (route.name !== "tasks") return;
      if (
        route.query.q !== undefined ||
        route.query.status !== undefined ||
        route.query.task !== undefined
      ) {
        searchQuery.value =
          typeof route.query.q === "string" ? route.query.q : "";
        statusFilter.value =
          typeof route.query.status === "string" ? route.query.status : "all";
      }
      selectedTaskId.value =
        typeof route.query.task === "string" ? Number(route.query.task) : null;
    },
    { immediate: true },
  );

  const selectionMode = ref(false);
  const actionSheetVisible = ref(false);
  const currentActiveTask = ref<Task | null>(null);

  const currentTask = computed(() => {
    return taskStore.tasks.find((task) => task.id === selectedTaskId.value);
  });

  const filteredTasks = computed(() => {
    const query = searchQuery.value.trim().toLowerCase();
    return taskStore.tasks.filter((task) => {
      const matchesStatus =
        statusFilter.value === "all" || task.status === statusFilter.value;
      if (!matchesStatus) return false;
      if (!query) return true;
      return [
        task.name,
        task.description,
        task.path,
        task.env_type,
        task.env_version,
      ]
        .filter(Boolean)
        .join(" ")
        .toLowerCase()
        .includes(query);
    });
  });

  const sortedTasks = computed(() => {
    return [...filteredTasks.value].sort((a, b) => {
      if (a.is_pinned !== b.is_pinned) return a.is_pinned ? -1 : 1;

      const aRunning = a.status === "Running" ? 1 : 0;
      const bRunning = b.status === "Running" ? 1 : 0;
      if (aRunning !== bRunning) return bRunning - aRunning;

      return 0;
    });
  });

  watch(
    () => sortedTasks.value.map((task) => task.id).join(","),
    () => {
      if (
        typeof route.query.task === "string" &&
        selectedTaskId.value === Number(route.query.task) &&
        !sortedTasks.value.some((task) => task.id === selectedTaskId.value)
      )
        return;
      if (
        selectedTaskId.value !== null &&
        !sortedTasks.value.some((task) => task.id === selectedTaskId.value)
      ) {
        selectedTaskId.value = null;
      }
    },
  );

  const closeTask = () => {
    selectedTaskId.value = null;
    const { task: _task, ...query } = route.query;
    void router.replace({ query });
  };

  const selectTask = (task: Task) => {
    if (selectedTaskId.value === task.id) return;
    selectedTaskId.value = task.id;
    void router.replace({
      query: {
        q: searchQuery.value || undefined,
        status: statusFilter.value === "all" ? undefined : statusFilter.value,
        task: task.id,
      },
    });
    haptics.impact();
  };

  const openActionSheet = (task: Task) => {
    currentActiveTask.value = task;
    actionSheetVisible.value = true;
  };

  return {
    actionSheetVisible,
    activeDetailTab,
    currentActiveTask,
    currentTask,
    filteredTasks,
    searchQuery,
    selectedTaskId,
    selectTask,
    closeTask,
    selectionMode,
    sortedTasks,
    statusFilter,
    openActionSheet,
  };
}
