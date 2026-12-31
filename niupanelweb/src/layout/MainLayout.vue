<template>
  <div
    class="app-shell app-viewport"
    :class="{
      'navigation-collapsed': appearance.preferences.navigationCollapsed,
      'is-task-surface': route.name === 'tasks',
      'is-module-surface': [
        'overview',
        'environments',
        'git',
        'share',
        'apps',
        'extensions',
        'settings',
        'more',
        'webhook',
        'plugin-agents',
      ].includes(String(route.name)),
      'is-collection-surface':
        route.name === 'files' || route.name === 'variables',
    }"
  >
    <header class="app-topbar">
      <AppNavigation />
      <AppHeader @open-search="searchVisible = true" />
    </header>
    <div class="app-shell-body">
      <main class="app-shell-content" ref="workspaceElement">
        <router-view v-slot="{ Component, route: currentRoute }">
          <KeepAlive :max="16" exclude="PluginHostView">
            <component
              :is="Component"
              :key="
                String(currentRoute.name) + (currentRoute.params.pluginId || '')
              "
            />
          </KeepAlive>
        </router-view>
        <WorkspaceLayer />
      </main>
    </div>
    <CommandPalette v-model:visible="searchVisible" />
  </div>
</template>

<script setup lang="ts">
import { useResizeObserver } from "@vueuse/core";
import { useRoute } from "vue-router";
import { ref, onMounted, onUnmounted } from "vue";
import AppNavigation from "./components/AppNavigation.vue";
import AppHeader from "./components/AppHeader.vue";
import WorkspaceLayer from "@/components/workspace/WorkspaceLayer.vue";
import CommandPalette from "@/components/common/CommandPalette.vue";
import { useAppStore } from "@/stores/app";
import { useAppearanceStore } from "@/stores/appearance";
import { useWorkspaceStore } from "@/stores/workspace";
import { usePluginThemesStore } from "@/stores/pluginThemes";
import { useSystemSettings } from "@/composables/useSystemSettings";
import { useNativeShell } from "@/composables/useNativeShell";

const route = useRoute();
const app = useAppStore();
const appearance = useAppearanceStore();
const workspace = useWorkspaceStore();
const themes = usePluginThemesStore();
const searchVisible = ref(false);
const workspaceElement = ref<HTMLElement | null>(null);
const syncArea = () => {
  const element = workspaceElement.value!;
  workspace.setArea({
    width: element.clientWidth,
    height: element.clientHeight,
  });
};
useResizeObserver(workspaceElement, syncArea);
const { fetchSystemSettings } = useSystemSettings();
useNativeShell();

const isEditableTarget = (target: EventTarget | null) => {
  if (!(target instanceof HTMLElement)) return false;

  return !!target.closest(
    "input, textarea, [contenteditable='true'], .monaco-editor, .xterm",
  );
};

const handleKeydown = (e: KeyboardEvent) => {
  if ((e.metaKey || e.ctrlKey) && e.key === "k") {
    e.preventDefault();
    searchVisible.value = true;
    return;
  }

  if (app.isMobile || isEditableTarget(e.target)) return;

  const hasMod = e.metaKey || e.ctrlKey;
  const activeWindowId = workspace.activeWindowId;
  if (!activeWindowId) return;

  if (hasMod && e.key === "Tab") {
    e.preventDefault();
    workspace.focusNextWindow();
  } else if (hasMod && e.key.toLowerCase() === "w" && activeWindowId) {
    e.preventDefault();
    void workspace.requestCloseActiveWindow();
  } else if (hasMod && e.shiftKey && e.key.toLowerCase() === "m") {
    e.preventDefault();
    workspace.minimizeActiveWindow();
  } else if (hasMod && e.altKey && e.key === "ArrowLeft" && activeWindowId) {
    e.preventDefault();
    workspace.placeWindow(activeWindowId, "left");
  } else if (hasMod && e.altKey && e.key === "ArrowRight" && activeWindowId) {
    e.preventDefault();
    workspace.placeWindow(activeWindowId, "right");
  }
};

onMounted(() => {
  syncArea();
  window.addEventListener("keydown", handleKeydown);
  void fetchSystemSettings();
  void themes
    .loadThemes()
    .catch((error) => console.warn("Theme catalog unavailable", error));
});
onUnmounted(() => {
  window.removeEventListener("keydown", handleKeydown);
  workspace.setArea(null);
});
</script>
