import { computed, nextTick, ref, watch, type Ref } from "vue";
import { useAppStore } from "@/stores/app";
import { useUserStore } from "@/stores/user";
import { useWorkspaceStore } from "@/stores/workspace";
import { useRouter } from "vue-router";
import { commandItems, navItems } from "./staticItems";
import type { PaletteItem } from "./types";

type UseCommandPaletteControllerOptions = {
  close: () => void;
  environments: Ref<PaletteItem[]>;
  focusSearchInput: () => void;
  loadPaletteData: () => Promise<void>;
  tasks: Ref<PaletteItem[]>;
  variables: Ref<PaletteItem[]>;
  visible: Ref<boolean>;
};

const matchesPaletteQuery = (item: PaletteItem, query: string) => {
  return (
    item.title.toLowerCase().includes(query) ||
    (item.desc && item.desc.toLowerCase().includes(query))
  );
};

export function useCommandPaletteController({
  close,
  environments,
  focusSearchInput,
  loadPaletteData,
  tasks,
  variables,
  visible,
}: UseCommandPaletteControllerOptions) {
  const router = useRouter();
  const app = useAppStore();
  const user = useUserStore();
  const workspace = useWorkspaceStore();
  const searchQuery = ref("");
  const activeIndex = ref(0);

  const filteredResults = computed(() => {
    if (!searchQuery.value) return [];

    const query = searchQuery.value.toLowerCase();
    const matches = (item: PaletteItem) => matchesPaletteQuery(item, query);

    return [
      ...navItems.filter(matches),
      ...tasks.value.filter(matches),
      ...variables.value.filter(matches),
      ...environments.value.filter(matches),
      ...commandItems.filter(matches),
    ].slice(0, 12);
  });

  watch(visible, (newVal) => {
    if (newVal) {
      searchQuery.value = "";
      activeIndex.value = 0;
      void loadPaletteData();
      void nextTick(() => {
        focusSearchInput();
      });
    }
  });

  watch(searchQuery, () => {
    activeIndex.value = 0;
  });

  const navigateDown = () => {
    if (activeIndex.value < filteredResults.value.length - 1) {
      activeIndex.value++;
    }
  };

  const navigateUp = () => {
    if (activeIndex.value > 0) {
      activeIndex.value--;
    }
  };

  const runCommand = async (item: PaletteItem) => {
    if (item.action === "logout") {
      if (!(await workspace.requestCloseAll())) return;
      await user.logout();
      await router.replace("/login");
    } else if (item.action === "refresh") {
      window.location.reload();
    } else if (item.action === "toggle_theme") {
      app.toggleDark();
    } else if (item.action === "import_task_url") {
      const route = router.currentRoute.value;
      await router.push({
        name: "tasks",
        query: {
          ...(route.name === "tasks" ? route.query : {}),
          action: "import",
        },
      });
    }
  };

  const selectItem = (index = activeIndex.value) => {
    const item = filteredResults.value[index];
    if (!item) return;

    if (item.path) {
      void router.push({ path: item.path, query: item.query });
    } else if (item.type === "command") {
      runCommand(item);
    }

    close();
  };

  const selectActiveItem = () => {
    selectItem(activeIndex.value);
  };

  return {
    activeIndex,
    filteredResults,
    navigateDown,
    navigateUp,
    searchQuery,
    selectActiveItem,
    selectItem,
  };
}
