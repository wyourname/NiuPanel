<template>
  <div class="collection-workspace apps-workspace">
    <h1 class="sr-only">应用</h1>
    <header class="collection-toolbar">
      <label class="collection-search"
        ><span class="i-ep-search" aria-hidden="true" /><input
          v-model="query"
          type="search"
          aria-label="搜索应用"
          placeholder="搜索应用名称或说明"
      /></label>
      <div class="collection-actions">
        <RouterLink
          v-if="hasPermission('setting:read')"
          to="/extensions"
          class="collection-button"
          ><span class="i-ep-setting" />管理扩展</RouterLink
        >
      </div>
    </header>
    <section class="collection-panel" aria-label="可用应用">
      <div
        v-if="!plugins.loaded"
        class="collection-empty"
        :role="plugins.loading ? 'status' : 'alert'"
      >
        <span class="i-carbon-application text-3xl text-muted" />
        <h2>{{ plugins.loading ? "正在读取应用" : "应用列表未能加载" }}</h2>
        <p v-if="!plugins.loading">检查连接后重试，已安装的应用不会被修改。</p>
        <button
          v-if="!plugins.loading"
          type="button"
          class="collection-button"
          @click="retry"
        >
          重新加载
        </button>
      </div>
      <div
        v-else-if="applications.length"
        class="applications-list custom-scrollbar"
      >
        <RouterLink
          v-for="entry in applications"
          :key="entry.plugin_id"
          :to="
            pluginPageLocation(
              entry.plugin_id,
              primaryPluginRoute(entry)?.path || '/',
            )
          "
          class="application-link"
          ><span
            :class="primaryPluginRoute(entry)?.icon || 'i-ep-box'"
            class="text-2xl text-primary" /><span class="min-w-0 flex-1"
            ><strong class="block truncate text-sm font-semibold">{{
              primaryPluginRoute(entry)?.title || entry.name
            }}</strong
            ><span class="mt-1 block truncate text-xs text-secondary">{{
              entry.description || entry.name
            }}</span></span
          ><span class="i-ep-arrow-right text-muted"
        /></RouterLink>
      </div>
      <div v-else class="collection-empty">
        <span class="i-carbon-application text-3xl text-muted" />
        <h2>{{ query ? "没有匹配的应用" : "还没有可用应用" }}</h2>
        <p>
          {{
            query
              ? "试试其他关键词，或清空搜索。"
              : "应用由已安装并启用的扩展提供。"
          }}
        </p>
        <RouterLink
          v-if="!query && hasPermission('setting:read')"
          to="/extensions"
          class="collection-button is-primary"
          >浏览扩展</RouterLink
        >
      </div>
      <footer class="collection-status">
        <span>{{ applications.length }} 个应用</span>
      </footer>
    </section>
  </div>
</template>
<script setup lang="ts">
import { computed, ref } from "vue";
import { useAppStore } from "@/stores/app";
import { primaryPluginRoute, usePluginAppsStore } from "@/stores/pluginApps";
import { hasPermission } from "@/utils/permission";
import { pluginPageLocation } from "@/utils/pluginRoutes";
const app = useAppStore();
const plugins = usePluginAppsStore();
const query = ref("");
const retry = () =>
  plugins
    .loadApps({ force: true })
    .catch((error) => console.warn("Application registry unavailable", error));
const applications = computed(() =>
  (app.isMobile ? plugins.mobileApps : plugins.desktopApps).filter((item) =>
    `${item.name} ${item.description}`
      .toLowerCase()
      .includes(query.value.trim().toLowerCase()),
  ),
);
</script>
<style scoped>
.applications-list {
  display: grid;
  grid-template-columns: repeat(auto-fill, minmax(min(100%, 300px), 1fr));
  column-gap: 24px;
  align-content: start;
  min-height: 0;
  flex: 1;
  overflow-y: auto;
  padding-inline: 16px;
}
.application-link {
  display: flex;
  align-items: center;
  gap: 16px;
  min-width: 0;
  min-height: 88px;
  padding: 16px 4px;
  border-bottom: 1px solid var(--border-light);
  color: var(--text-default);
  text-decoration: none;
}
.application-link:hover,
.application-link:focus-visible {
  color: var(--el-color-primary);
  background: var(--bg-soft);
}
</style>
