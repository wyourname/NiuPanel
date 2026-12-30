<template>
  <PluginHostView
    v-if="agentApp"
    :plugin-id="agentApp.plugin_id"
    :route-path="pluginRoutePath"
    :route-query="pluginRouteQuery"
    @navigate="handlePluginNavigate"
  />

  <div
    v-else-if="pluginApps.loading && !pluginApps.loaded"
    class="h-full min-h-[260px] flex-center bg-base text-sm font-medium text-muted"
  >
    正在读取智能代理应用…
  </div>

  <section v-else class="collection-workspace">
    <div class="collection-panel collection-empty" aria-label="智能代理不可用">
      <span class="i-carbon-bot text-3xl text-muted" aria-hidden="true" />
      <h1 class="text-base font-semibold">当前没有可用的智能代理应用</h1>
      <p>
        {{
          canManageExtensions
            ? "在扩展管理中检查并启用支持智能代理的应用，再回到这里使用。"
            : "请联系管理员启用智能代理应用，或为当前账号分配访问权限。"
        }}
      </p>
      <button
        v-if="canManageExtensions"
        type="button"
        class="collection-button is-primary"
        @click="openPluginSettings"
      >
        前往扩展管理
      </button>
    </div>
  </section>
</template>

<script setup lang="ts">
import { computed, onMounted, ref, watch } from "vue";
import { useRoute, useRouter } from "vue-router";
import {
  primaryPluginAppForCapability,
  primaryPluginRoute,
  usePluginAppsStore,
} from "@/stores/pluginApps";
import { normalizePluginRoute } from "@/utils/pluginRoutes";
import PluginHostView from "@/views/plugins/PluginHostView.vue";
import { hasPermission } from "@/utils/permission";

const canManageExtensions = computed(() => hasPermission("setting:read"));
const route = useRoute();
const router = useRouter();
const pluginApps = usePluginAppsStore();
const pluginRoutePath = ref("");
const pluginRouteQuery = ref<Record<string, unknown>>({});
const mountedPluginId = ref<string | null>(null);

const isPluginAgentsRoute = computed(() => route.name === "plugin-agents");

const agentApp = computed(() =>
  primaryPluginAppForCapability(pluginApps.apps, "agents"),
);

const aliasRoutePath = computed(() => {
  const match = route.params.pathMatch;
  if (Array.isArray(match)) return match.join("/");
  return typeof match === "string" ? match : "";
});

const aliasRouteQuery = computed<Record<string, unknown>>(() => ({
  ...route.query,
}));

const resetPluginRoute = () => {
  const app = agentApp.value;
  if (!app) {
    mountedPluginId.value = null;
    pluginRoutePath.value = "";
    pluginRouteQuery.value = {};
    return;
  }

  const primaryRoute = primaryPluginRoute(app);
  const normalized = isPluginAgentsRoute.value
    ? {
        routePath: aliasRoutePath.value,
        routeQuery: aliasRouteQuery.value,
      }
    : normalizePluginRoute(app.plugin_id, primaryRoute?.path);
  mountedPluginId.value = app.plugin_id;
  pluginRoutePath.value = normalized.routePath;
  pluginRouteQuery.value = normalized.routeQuery;
};

const handlePluginNavigate = async (path: string) => {
  const app = agentApp.value;
  if (!app) return;

  const normalized = normalizePluginRoute(app.plugin_id, path);
  pluginRoutePath.value = normalized.routePath;
  pluginRouteQuery.value = normalized.routeQuery;

  if (isPluginAgentsRoute.value) {
    const aliasPath = normalized.routePath
      ? `/plugins/agents/${normalized.routePath}`
      : "/plugins/agents";
    await router.push({
      path: aliasPath,
      query: normalized.routeQuery as Record<string, string>,
    });
  }
};

const openPluginSettings = async () => {
  await router.push({ name: "extensions" });
};

onMounted(async () => {
  await pluginApps.loadApps().catch(() => undefined);
  resetPluginRoute();
});

watch(
  () => [
    agentApp.value?.plugin_id ?? null,
    isPluginAgentsRoute.value,
    aliasRoutePath.value,
    JSON.stringify(aliasRouteQuery.value),
  ],
  ([pluginId]) => {
    if (pluginId !== mountedPluginId.value) resetPluginRoute();
    if (isPluginAgentsRoute.value) resetPluginRoute();
  },
);
</script>
