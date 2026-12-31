<template>
  <nav
    class="app-navigation"
    :class="{ 'is-task-route': route.name === 'tasks' }"
    aria-label="主导航"
  >
    <RouterLink class="navigation-brand" to="/tasks" :title="systemName">
      <img
        v-if="logoUrl"
        :src="logoUrl"
        alt=""
        class="h-8 w-8 rounded-lg object-cover"
      />
      <svg
        v-else
        class="navigation-mark"
        viewBox="0 0 32 32"
        fill="none"
        aria-hidden="true"
      >
        <path
          d="M7 24V8l18 16V8"
          stroke="currentColor"
          stroke-width="4"
          stroke-linecap="round"
          stroke-linejoin="round"
        />
      </svg>
      <span class="navigation-brand-name">{{ systemName }}</span>
    </RouterLink>
    <div class="navigation-tabs" aria-label="底部 Dock">
      <div class="navigation-dock-items">
        <div
          v-for="item in primaryItems"
          :key="item.id"
          class="navigation-dock-item"
        >
          <RouterLink
            :to="{ name: item.routeName }"
            class="navigation-link"
            :class="{ 'is-active': item.id === 'apps' && isPluginRoute }"
            active-class="is-active"
            @click="workspace.minimizeAll()"
          >
            <span :class="item.icon" aria-hidden="true"></span
            ><span>{{ item.title }}</span>
          </RouterLink>
          <button
            v-if="customFavoriteIds.has(item.id)"
            type="button"
            class="navigation-pin navigation-dock-unpin"
            :aria-label="`取消固定${item.title}`"
            :title="`取消固定${item.title}`"
            @click.stop="appearance.toggleFavorite(item.id)"
          >
            <span class="i-ep-close" aria-hidden="true"></span>
          </button>
        </div>
      </div>
      <span class="navigation-dock-divider" aria-hidden="true"></span>
      <el-popover
        v-model:visible="moreOpen"
        placement="top-end"
        :width="280"
        trigger="click"
        popper-class="navigation-menu"
      >
        <template #reference>
          <button
            type="button"
            class="navigation-link navigation-more"
            :class="{ 'is-active': overflowActive }"
            aria-label="更多功能"
          >
            <span :class="moreEntry.icon" aria-hidden="true"></span
            ><span>{{ moreEntry.title }}</span>
          </button>
        </template>
        <div class="navigation-menu-groups">
          <section v-for="group in overflowGroups" :key="group.title">
            <h2>{{ group.title }}</h2>
            <div
              v-for="item in group.items"
              :key="item.id"
              class="navigation-menu-row"
            >
              <RouterLink
                :to="{ name: item.routeName }"
                class="navigation-menu-link"
                active-class="is-active"
                @click="workspace.minimizeAll()"
                ><span :class="item.icon"></span>{{ item.title }}</RouterLink
              >
              <button
                type="button"
                class="navigation-pin"
                :aria-label="`${appearance.preferences.favorites.includes(item.id) ? '取消固定' : '固定'}${item.title}`"
                @click="appearance.toggleFavorite(item.id)"
              >
                <span class="i-ep-star"></span>
              </button>
            </div>
          </section>
        </div>
      </el-popover>
    </div>
  </nav>
  <nav
    v-if="!workspace.activeWindow"
    class="mobile-navigation"
    aria-label="主导航"
  >
    <RouterLink
      v-for="item in mobileItems"
      :key="item.id"
      :to="{ name: item.routeName }"
      class="mobile-navigation-link"
      :class="{ 'is-active': activeMobileRoute === item.routeName }"
      :aria-current="activeMobileRoute === item.routeName ? 'page' : undefined"
    >
      <span :class="item.icon" class="text-[21px]"></span>
      <span>{{ item.title }}</span>
    </RouterLink>
  </nav>
</template>

<script setup lang="ts">
import { useRoute } from "vue-router";
import { computed, ref, watch } from "vue";
import { useAppearanceStore } from "@/stores/appearance";
import { useWorkspaceStore } from "@/stores/workspace";
import { useSystemSettings } from "@/composables/useSystemSettings";
import { workspaceAppMap } from "@/workspace/apps";
import { availableNavigation, desktopDockEntries } from "../navigation";

const moreEntry = workspaceAppMap.get("more")!;
const route = useRoute();
const moreOpen = ref(false);
watch(
  () => route.fullPath,
  () => {
    moreOpen.value = false;
  },
);
const appearance = useAppearanceStore();
const builtInDockItemIds = new Set(["tasks", "files", "variables", "apps"]);
const customFavoriteIds = computed(
  () =>
    new Set(
      appearance.preferences.favorites.filter(
        (id) => !builtInDockItemIds.has(id),
      ),
    ),
);
const workspace = useWorkspaceStore();
const { systemName, logoUrl } = useSystemSettings();
const items = computed(availableNavigation);
const groups = computed(() => {
  const favorites = appearance.preferences.favorites;
  return [
    {
      title: "已固定",
      items: items.value.filter((item) => favorites.includes(item.id)),
    },
    ...["常用", "工具", "系统"].map((title) => ({
      title,
      items: items.value.filter(
        (item) => item.group === title && !favorites.includes(item.id),
      ),
    })),
  ].filter((group) => group.items.length);
});
const primaryItems = computed(() =>
  desktopDockEntries(items.value, appearance.preferences, route.name),
);
const overflowGroups = computed(() => {
  const primaryIds = new Set(primaryItems.value.map((item) => item.id));
  return groups.value
    .map((group) => ({
      ...group,
      items: group.items.filter((item) => !primaryIds.has(item.id)),
    }))
    .filter((group) => group.items.length > 0);
});
const overflowActive = computed(
  () =>
    !isPluginRoute.value &&
    overflowGroups.value.some((group) =>
      group.items.some((item) => item.routeName === route.name),
    ),
);
const isPluginRoute = computed(
  () => route.name === "plugin-app" || route.name === "plugin-agents",
);
const mobileItems = computed(() => [
  ...["overview", "tasks", ...appearance.preferences.mobileShortcuts].flatMap(
    (id) => items.value.find((item) => item.id === id) ?? [],
  ),
  workspaceAppMap.get("more")!,
]);
const activeMobileRoute = computed(() => {
  const current = isPluginRoute.value ? "apps" : route.name;
  return mobileItems.value.some((item) => item.routeName === current)
    ? current
    : "more";
});
</script>

<style scoped>
.navigation-dock-item {
  position: relative;
  flex: 0 0 58px;
}

.navigation-dock-unpin {
  position: absolute;
  top: 2px;
  right: 2px;
  z-index: 1;
  width: 20px;
  height: 20px;
  border-radius: 6px;
  background: var(--chrome-bg);
  color: var(--chrome-muted);
  opacity: 0;
  pointer-events: none;
  transition: opacity 0.12s ease-out;
}

.navigation-dock-item:hover .navigation-dock-unpin,
.navigation-dock-item:focus-within .navigation-dock-unpin {
  opacity: 1;
  pointer-events: auto;
}

.navigation-dock-unpin > span {
  font-size: 12px;
}

@media (prefers-reduced-motion: reduce) {
  .navigation-dock-unpin {
    transition: none;
  }
}
</style>
