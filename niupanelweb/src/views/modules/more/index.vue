<template>
  <div class="collection-workspace more-workspace">
    <h1 class="sr-only">更多功能</h1>
    <header class="collection-toolbar">
      <label class="collection-search"
        ><span class="i-ep-search" aria-hidden="true" /><input
          v-model="query"
          type="search"
          aria-label="查找更多功能"
          placeholder="查找功能或用途"
      /></label>
    </header>
    <div class="more-directory custom-scrollbar">
      <section v-for="group in groups" :key="group.id" class="more-group">
        <h2>{{ group.label }}</h2>
        <nav :aria-label="group.label" class="more-group-card">
          <RouterLink
            v-for="item in group.items"
            :key="item.id"
            :to="{ name: item.routeName }"
            class="more-navigation-link"
            ><span class="more-item-icon"
              ><span :class="item.icon" /></span
            ><span class="min-w-0 flex-1"
              ><strong>{{ item.title }}</strong></span
            ><span class="i-ep-arrow-right text-xs text-muted"
          /></RouterLink>
        </nav>
      </section>
      <div v-if="!groups.length" class="collection-empty">
        <h2>没有匹配的功能</h2>
      </div>
    </div>
  </div>
</template>
<script setup lang="ts">
import { computed, ref } from "vue";
import { useAppearanceStore } from "@/stores/appearance";
import { availableNavigation, desktopDockEntries } from "@/layout/navigation";
import { useAppStore } from "@/stores/app";
import { useRoute } from "vue-router";
const appearance = useAppearanceStore();
const app = useAppStore();
const route = useRoute();
const items = computed(() => {
  const available = availableNavigation();
  const dockIds = app.isMobile
    ? ["overview", "tasks", ...appearance.preferences.mobileShortcuts]
    : desktopDockEntries(available, appearance.preferences, route.name).map(
        (item) => item.id,
      );
  return available.filter((item) => !dockIds.includes(item.id));
});
const query = ref("");
const descriptions: Record<string, string> = {
  overview: "待处理任务、运行状态与系统监控",
  variables: "管理任务和全局环境变量",
  environments: "安装运行环境并管理依赖",
  extensions: "扩展安装、更新和权限",
  git: "同步脚本仓库并导入任务",
  share: "订阅脚本、导入资源与云端分发",
  terminal: "打开服务器交互式终端",
  settings: "账户、通知、安全与系统维护",
  tasks: "查看执行状态和日志",
  files: "浏览脚本并编辑文件",
  apps: "打开已启用的扩展应用",
};
const groups = computed(() =>
  [
    { id: "常用", label: "工作空间" },
    { id: "工具", label: "运行与资源" },
    { id: "系统", label: "面板管理" },
  ]
    .map((group) => ({
      ...group,
      items: items.value.filter(
        (item) =>
          item.group === group.id &&
          `${item.title} ${descriptions[item.id] || ""}`
            .toLowerCase()
            .includes(query.value.trim().toLowerCase()),
      ),
    }))
    .filter((group) => group.items.length),
);
</script>
<style scoped>
.more-directory {
  flex: 1;
  min-height: 0;
  overflow-y: auto;
  display: grid;
  align-content: start;
  grid-template-columns: repeat(auto-fit, minmax(min(100%, 300px), 1fr));
  gap: 20px;
}
.more-group h2 {
  margin: 0 4px 8px;
  font-size: 12px;
  color: var(--text-muted);
  font-weight: 500;
}
.more-group-card {
  overflow: hidden;
  border: 1px solid var(--border-light);
  border-radius: 12px;
  background: var(--bg-card);
  box-shadow: var(--shadow-surface);
}
.more-navigation-link {
  display: flex;
  align-items: center;
  gap: 12px;
  min-width: 0;
  min-height: 54px;
  padding: 10px 14px;
  border-bottom: 1px solid var(--border-light);
  color: var(--text-default);
  text-decoration: none;
  transition:
    background-color 0.14s ease,
    color 0.14s ease;
}
.more-navigation-link:last-child {
  border-bottom: 0;
}
.more-item-icon {
  display: grid;
  place-items: center;
  width: 34px;
  height: 34px;
  flex-shrink: 0;
  border: 1px solid var(--border-light);
  border-radius: 8px;
  background: var(--bg-subtle);
  color: var(--text-secondary);
  font-size: 17px;
  transition:
    background-color 0.14s ease,
    color 0.14s ease,
    border-color 0.14s ease;
}
.more-navigation-link strong {
  display: block;
  font-size: 13.5px;
  font-weight: 600;
}
.more-navigation-link:hover,
.more-navigation-link:focus-visible {
  background: var(--bg-subtle);
  color: var(--text-default);
}
.more-navigation-link:hover .more-item-icon {
  background: var(--accent-subtle-bg);
  border-color: var(--accent-subtle-border);
  color: var(--accent-subtle-text);
}
@media (max-width: 768px) {
  .more-directory {
    padding: 0 12px 12px;
    gap: 16px;
  }
}
</style>
