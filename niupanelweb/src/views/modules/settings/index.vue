<template>
  <div class="collection-workspace settings-workspace">
    <h1 class="sr-only">系统设置</h1>
    <header class="collection-toolbar">
      <label class="collection-search"
        ><span class="i-ep-search" aria-hidden="true" /><input
          v-model="settingsQuery"
          type="search"
          aria-label="搜索设置"
          placeholder="查找设置或用途"
      /></label>
    </header>
    <section class="collection-panel settings-layout">
      <aside
        class="settings-navigation"
        :class="{ 'is-mobile': appStore.isMobile }"
        aria-label="设置分类"
      >
        <div
          v-for="group in settingsGroups"
          :key="group.label"
          class="settings-nav-group"
        >
          <h2>{{ group.label }}</h2>
          <button
            v-for="item in group.items"
            :key="item.id"
            type="button"
            class="settings-nav-item"
            :class="{
              'is-active': !appStore.isMobile && activeSection === item.id,
            }"
            :aria-label="item.label"
            :title="item.desc"
            :aria-current="
              !appStore.isMobile && activeSection === item.id
                ? 'page'
                : undefined
            "
            @click="selectSection(item.id)"
          >
            <span :class="item.icon" class="settings-nav-icon" /><span
              class="min-w-0 flex-1"
              ><strong>{{ item.label }}</strong
              ><span
                v-if="appStore.isMobile"
                class="settings-nav-description"
                >{{ item.desc }}</span
              ></span
            ><span
              v-if="appStore.isMobile"
              class="i-ep-arrow-right text-muted"
            />
          </button>
        </div>
        <div
          v-if="!settingsGroups.length"
          class="p-4 text-sm text-secondary"
          role="status"
        >
          没有匹配的设置，试试其他关键词。
        </div>
      </aside>
      <main
        v-if="!appStore.isMobile"
        :key="activeSection"
        class="settings-content custom-scrollbar"
      >
        <component :is="currentComponent" />
      </main>
    </section>
    <section
      v-if="appStore.isMobile && drawerVisible"
      class="mobile-navigation-safe settings-mobile-section fixed inset-0 z-[45] flex flex-col bg-base"
      :aria-label="currentMenuItem?.label"
    >
      <header
        class="safe-top-header shrink-0 border-b border-light bg-card px-3 pt-safe flex items-center gap-3"
      >
        <button
          type="button"
          class="collection-icon-button"
          aria-label="返回设置分类"
          @click="drawerVisible = false"
        >
          <span class="i-ep-back" />
        </button>
        <h2 class="text-base font-semibold">{{ currentMenuItem?.label }}</h2>
      </header>
      <main class="settings-mobile-content custom-scrollbar">
        <component :is="currentComponent" :key="activeSection" />
      </main>
    </section>
  </div>
</template>
<script setup lang="ts">
import { ref, computed, watch } from "vue";
import { useRoute } from "vue-router";
import AppearanceTab from "./AppearanceTab.vue";
import GeneralTab from "@/views/modules/settings/GeneralTab.vue";
import NotificationTab from "@/views/modules/settings/NotificationTab.vue";
import SecurityTab from "@/views/modules/settings/SecurityTab.vue";
import MaintenanceTab from "@/views/modules/settings/MaintenanceTab.vue";
import AboutTab from "@/views/modules/settings/AboutTab.vue";
import ApiDocumentsTab from "@/views/modules/settings/ApiDocumentsTab.vue";
import ApiKeyTab from "@/views/modules/settings/ApiKeyTab.vue";
import AuditLogTab from "@/views/modules/settings/AuditLogTab.vue";
import { useAppStore } from "../../../stores/app";
import { useHaptics } from "../../../composables/useHaptics";
import { useMobileBackCloseAction } from "@/composables/useMobileBackCloseAction";

const appStore = useAppStore();
const route = useRoute();
const haptics = useHaptics();
const activeSection = ref("basic");
const settingsQuery = ref("");
const drawerVisible = ref(false);
useMobileBackCloseAction({
  appStore,
  visible: drawerVisible,
  close: () => {
    drawerVisible.value = false;
  },
});
const menuItems = [
  {
    id: "appearance",
    label: "外观与布局",
    desc: "主题色、密度与导航",
    icon: "i-ep-brush",
    colorClass: "accent-subtle",
    component: AppearanceTab,
  },
  {
    id: "basic",
    label: "常规设置",
    desc: "品牌、时区与任务并发",
    icon: "i-ep-setting",
    colorClass: "bg-blue-50 dark:bg-blue-950/25 text-blue-500",
    component: GeneralTab,
  },
  {
    id: "notification",
    label: "通知配置",
    desc: "Webhook 和 SMTP 邮件服务器配置",
    icon: "i-ep-bell",
    colorClass: "bg-orange-50 dark:bg-orange-950/25 text-orange-500",
    component: NotificationTab,
  },
  {
    id: "security",
    label: "隐私与安全",
    desc: "账户、密码与会话",
    icon: "i-ep-lock",
    colorClass: "bg-rose-50 dark:bg-rose-950/25 text-rose-500",
    component: SecurityTab,
  },
  {
    id: "keys",
    label: "API 访问",
    desc: "SDK 调用和自动化脚本的安全访问令牌",
    icon: "i-ep-key",
    colorClass: "bg-amber-50 dark:bg-amber-950/25 text-amber-500",
    component: ApiKeyTab,
  },
  {
    id: "docs",
    label: "API 文档",
    desc: "系统开放接口定义和开发者文档",
    icon: "i-ep-document",
    colorClass: "bg-cyan-50 dark:bg-cyan-950/25 text-cyan-500",
    component: ApiDocumentsTab,
  },
  {
    id: "audit",
    label: "审计日志",
    desc: "关键操作记录",
    icon: "i-ep-list",
    colorClass: "bg-emerald-50 dark:bg-emerald-950/25 text-emerald-500",
    component: AuditLogTab,
  },
  {
    id: "maintenance",
    label: "系统维护",
    desc: "数据库备份、数据恢复及运行日志清理",
    icon: "i-ep-tools",
    colorClass: "bg-indigo-50 dark:bg-indigo-950/25 text-indigo-500",
    component: MaintenanceTab,
  },
  {
    id: "about",
    label: "版本与更新",
    desc: "管理完整 Panel Release 的更新通道、版本与回退",
    icon: "i-ep-info-filled",
    colorClass: "bg-slate-100 dark:bg-slate-800/35 text-slate-500",
    component: AboutTab,
  },
];

const syncSectionFromRoute = () => {
  const section =
    typeof route.query.section === "string" ? route.query.section : "";
  if (menuItems.some((item) => item.id === section)) {
    activeSection.value = section;
    if (appStore.isMobile) drawerVisible.value = true;
  }
};

watch(() => route.query.section, syncSectionFromRoute, { immediate: true });

const currentMenuItem = computed(() =>
  menuItems.find((i) => i.id === activeSection.value),
);
const currentComponent = computed(() => currentMenuItem.value?.component);

const openSection = (id: string) => {
  haptics.impact();
  activeSection.value = id;
  drawerVisible.value = true;
};
const settingsGroups = computed(() =>
  [
    { label: "偏好与账号", ids: ["appearance", "basic", "security"] },
    { label: "通知与访问", ids: ["notification", "keys", "docs"] },
    { label: "系统运维", ids: ["audit", "maintenance", "about"] },
  ]
    .map((group) => ({
      ...group,
      items: menuItems.filter(
        (item) =>
          group.ids.includes(item.id) &&
          `${item.label} ${item.desc}`
            .toLowerCase()
            .includes(settingsQuery.value.trim().toLowerCase()),
      ),
    }))
    .filter((group) => group.items.length),
);
const selectSection = (id: string) => {
  if (appStore.isMobile) openSection(id);
  else activeSection.value = id;
};
</script>

<style scoped>
.settings-content :deep(.settings-form-grid) {
  grid-template-columns: repeat(auto-fit, minmax(min(100%, 240px), 1fr));
}

.settings-layout {
  flex-direction: row;
}
.settings-navigation {
  width: 216px;
  flex-shrink: 0;
  overflow-y: auto;
  padding: 14px 10px;
  border-right: 1px solid var(--border-light);
  background: var(--bg-subtle);
}
.settings-nav-group + .settings-nav-group {
  margin-top: 18px;
}
.settings-nav-group h2 {
  margin: 0 10px 6px;
  color: var(--text-muted);
  font-size: 11px;
  font-weight: 500;
}
.settings-nav-item {
  display: flex;
  align-items: center;
  gap: 9px;
  width: 100%;
  min-height: 36px;
  padding: 6px 10px;
  border: 0;
  border-radius: 7px;
  text-align: left;
  cursor: pointer;
  color: var(--text-secondary);
  background: transparent;
  transition:
    background-color 0.14s ease,
    color 0.14s ease;
}
.settings-nav-item strong {
  font-size: 13px;
  font-weight: 500;
}
.settings-nav-item:hover {
  color: var(--text-default);
  background: var(--bg-card);
}
.settings-nav-item.is-active {
  color: var(--accent-subtle-text);
  background: var(--accent-subtle-bg);
}
.settings-nav-item.is-active strong {
  font-weight: 600;
}
.settings-nav-icon {
  flex-shrink: 0;
  font-size: 16px;
}
.settings-content {
  flex: 1;
  min-width: 0;
  min-height: 0;
  overflow-y: auto;
  padding: 24px 28px;
}
.settings-content :deep(.el-button:not(.is-link)) {
  min-height: 36px;
}
.settings-mobile-content {
  flex: 1;
  min-height: 0;
  overflow-y: auto;
  padding: 16px;
}
@media (max-width: 768px) {
  .settings-navigation {
    width: 100%;
    border: 0;
    padding: 8px 12px 16px;
    background: var(--bg-card);
  }
  .settings-nav-group + .settings-nav-group {
    margin-top: 16px;
  }
  .settings-nav-item {
    gap: 14px;
    min-height: 68px;
    border-bottom: 1px solid var(--border-light);
    border-radius: 0;
    padding-inline: 4px;
  }
  .settings-nav-item strong {
    display: block;
    font-size: 14px;
  }
  .settings-nav-description {
    display: block;
    margin-top: 5px;
    color: var(--text-secondary);
    font-size: 12px;
    line-height: 1.5;
  }
  .settings-mobile-content :deep(button),
  .settings-mobile-content :deep(.el-button) {
    min-height: 44px;
  }
}

@container collection (max-width:760px) {
  .settings-navigation:not(.is-mobile) {
    width: 180px;
  }
  .settings-content {
    padding: 16px;
  }
}
@container collection (max-width:480px) {
  .settings-navigation:not(.is-mobile) {
    width: 64px;
  }
  .settings-navigation:not(.is-mobile) h2,
  .settings-navigation:not(.is-mobile)
    .settings-nav-item
    > span:not(.settings-nav-icon) {
    display: none;
  }
  .settings-navigation:not(.is-mobile) .settings-nav-item {
    justify-content: center;
    gap: 0;
    padding: 8px;
  }
}
</style>
