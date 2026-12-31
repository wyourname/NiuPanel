<template>
  <div class="app-header">
    <h1
      v-if="route.name !== 'tasks'"
      class="header-page-title min-w-0 flex-1 truncate text-[16px] font-semibold"
    >
      {{ pageTitle }}
    </h1>
    <NetworkRateDisplay
      :compact="app.isMobile"
      class="header-network-rate shrink-0"
      :upload="metrics?.network_upload_speed"
      :download="metrics?.network_download_speed"
    />
    <div v-if="!app.isMobile" class="header-tools">
      <button
        v-if="
          currentApp &&
          ('plugin_id' in currentApp || currentApp.launchPolicy === 'multi')
        "
        type="button"
        class="header-button"
        @click="openWindow"
        aria-label="在新窗口打开"
      >
        <span class="i-ep-copy-document text-base"></span
        ><span class="hidden xl:inline">新窗口</span>
      </button>
      <el-dropdown
        v-if="workspace.windows.length"
        trigger="click"
        @command="workspace.focusWindow"
      >
        <button type="button" class="header-button" aria-label="已打开的窗口">
          <span class="i-ep-monitor text-base"></span
          ><span>{{ workspace.windows.length }}</span>
        </button>
        <template #dropdown>
          <el-dropdown-menu>
            <el-dropdown-item
              v-for="item in workspace.windows"
              :key="item.id"
              :command="item.id"
            >
              <span :class="item.icon" class="mr-2"></span>{{ item.title
              }}<span v-if="item.minimized" class="ml-3 text-muted"
                >已最小化</span
              >
            </el-dropdown-item>
          </el-dropdown-menu>
        </template>
      </el-dropdown>
    </div>
    <button
      type="button"
      class="header-button header-search"
      aria-label="全局搜索"
      @click="emit('open-search')"
    >
      <span class="i-ep-search text-sm"></span
      ><span class="hidden lg:inline">搜索</span
      ><kbd class="hidden xl:inline">Ctrl K</kbd>
    </button>
    <el-dropdown trigger="click" @command="accountCommand">
      <button type="button" class="header-account" aria-label="账户菜单">
        <span>{{ initial }}</span
        ><span class="hidden lg:inline truncate">{{
          user.userInfo.username
        }}</span
        ><span class="i-ep-arrow-down text-xs"></span>
      </button>
      <template #dropdown>
        <el-dropdown-menu>
          <el-dropdown-item command="security">账户与安全</el-dropdown-item>
          <el-dropdown-item command="appearance">外观与布局</el-dropdown-item>
          <el-dropdown-item command="theme">{{
            app.isDark ? "浅色模式" : "深色模式"
          }}</el-dropdown-item>
          <el-dropdown-item command="logout" divided>退出登录</el-dropdown-item>
        </el-dropdown-menu>
      </template>
    </el-dropdown>
  </div>
</template>

<script setup lang="ts">
import { computed } from "vue";
import { useRoute, useRouter } from "vue-router";
import { useAppStore } from "@/stores/app";
import { useUserStore } from "@/stores/user";
import { useWorkspaceStore } from "@/stores/workspace";
import { usePluginAppsStore } from "@/stores/pluginApps";
import { workspaceApps } from "@/workspace/apps";
import NetworkRateDisplay from "@/components/common/NetworkRateDisplay.vue";
import { useSystemMetrics } from "@/composables/useSystemMetrics";

const emit = defineEmits<{ (event: "open-search"): void }>();
const route = useRoute();
const router = useRouter();
const app = useAppStore();
const user = useUserStore();
const workspace = useWorkspaceStore();
const plugins = usePluginAppsStore();
const { metrics } = useSystemMetrics();
const initial = computed(() =>
  (user.userInfo.username || "U").slice(0, 1).toUpperCase(),
);
const currentApp = computed(() =>
  route.name === "plugin-app"
    ? plugins.getApp(String(route.params.pluginId))
    : workspaceApps.find((item) => item.routeName === route.name),
);
const pageTitle = computed(() => {
  const current = currentApp.value;
  if (current && "plugin_id" in current)
    return (
      current.ui.routes.find((item) => item.path === route.path)?.title ||
      current.name
    );
  return route.meta.title;
});

const openWindow = () => {
  if (route.name === "plugin-app") {
    const plugin = plugins.getApp(String(route.params.pluginId));
    if (plugin) workspace.openPluginAppWindow(plugin);
  } else {
    const entry = workspaceApps.find((item) => item.routeName === route.name);
    if (entry) workspace.openAppWindow(entry.id);
  }
};
const accountCommand = async (command: string) => {
  if (command === "theme") app.toggleDark();
  else if (command === "logout") {
    if (!(await workspace.requestCloseAll())) return;
    await user.logout();
    await router.replace("/login");
  } else await router.push({ name: "settings", query: { section: command } });
};
</script>
