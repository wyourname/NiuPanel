<template>
  <div class="extension-manager">
    <header
      class="collection-toolbar collection-toolbar--unified extension-toolbar"
      aria-label="扩展工具栏"
    >
      <label class="collection-search"
        ><span class="i-ep-search" aria-hidden="true" /><input
          v-model="searchQuery"
          type="search"
          aria-label="搜索扩展名称、ID 或能力"
          placeholder="搜索扩展、ID 或能力"
      /></label>
      <div class="collection-filter-bar">
        <div class="segmented-tabs" role="group" aria-label="扩展分类">
          <button
            v-for="view in views"
            :key="view.id"
            type="button"
            class="segmented-tabs__item"
            :class="{ 'is-active': activeView === view.id }"
            :aria-pressed="activeView === view.id"
            @click="activeView = view.id"
          >
            {{ view.label
            }}<span
              v-if="view.id === 'market' && market.updates.length"
              class="ml-1 text-xs"
              >{{ market.updates.length }}</span
            >
          </button>
        </div>
        <el-select
          v-if="activeView === 'installed'"
          v-model="statusFilter"
          aria-label="状态筛选"
          ><el-option label="全部状态" value="all" /><el-option
            label="已启用"
            value="enabled" /><el-option
            label="已禁用"
            value="disabled" /><el-option label="异常" value="error"
        /></el-select>
      </div>
      <div class="collection-actions">
        <button
          type="button"
          class="collection-icon-button"
          aria-label="刷新扩展"
          :disabled="loading"
          @click="loadAll"
        >
          <span
            class="i-ep-refresh"
            :class="{ 'animate-spin': loading }"
          /></button
        ><button
          type="button"
          class="collection-icon-button"
          aria-label="发布源设置"
          title="发布源设置"
          @click="marketSourcesDialogVisible = true"
        >
          <span class="i-ep-setting" /></button
        ><el-dropdown trigger="click" @command="openInstall"
          ><button type="button" class="collection-button is-primary">
            <span class="i-ep-plus" />安装扩展<span
              class="i-ep-arrow-down"
            /></button
          ><template #dropdown
            ><el-dropdown-menu
              ><el-dropdown-item command="upload"
                ><span class="i-ep-upload mr-2" />上传安装包</el-dropdown-item
              ><el-dropdown-item command="path"
                ><span
                  class="i-ep-folder-opened mr-2"
                />服务端路径</el-dropdown-item
              ></el-dropdown-menu
            ></template
          ></el-dropdown
        >
      </div>
    </header>
    <div class="collection-panel extension-content">
      <div v-if="loadError" class="collection-load-error" role="alert">
        <span>{{ loadError }}</span
        ><button type="button" class="collection-button" @click="loadAll">
          重新加载
        </button>
      </div>
      <section v-if="activeView === 'installed'">
        <div
          v-if="loading"
          class="h-40 flex-center text-[12px] font-semibold text-muted"
        >
          正在读取扩展...
        </div>
        <div
          v-else-if="visiblePlugins.length === 0"
          class="h-44 flex flex-col items-center justify-center gap-2 text-muted"
        >
          <span class="i-carbon-plug text-[24px]"></span>
          <span class="text-[12px] font-semibold">没有符合条件的扩展</span>
        </div>
        <div v-else class="extension-installed-list">
          <article
            v-for="item in visiblePlugins"
            :key="item.record.manifest.id"
            class="extension-row"
          >
            <div
              class="h-11 w-11 shrink-0 rounded-md flex-center md:h-10 md:w-10"
              :class="
                item.record.enabled ? 'accent-subtle' : 'bg-soft text-muted'
              "
            >
              <span :class="pluginIcon(item)" class="text-[17px]"></span>
            </div>
            <div class="extension-main">
              <div class="flex flex-wrap items-center gap-2">
                <h2 class="m-0 truncate text-[13px] font-bold text-default">
                  {{ item.record.manifest.name }}
                </h2>
                <span
                  v-for="capability in visibleCapabilities(item)"
                  :key="capability"
                  class="rounded bg-soft px-1.5 py-0.5 text-xs font-bold text-secondary"
                >
                  {{ capabilityLabel(capability) }}
                </span>
                <span
                  v-if="
                    !visibleCapabilities(item).length &&
                    item.record.manifest.ui?.enabled
                  "
                  class="rounded bg-amber-500/10 px-1.5 py-0.5 text-xs font-bold text-amber-700 dark:text-amber-300"
                >
                  同源原生 UI
                </span>
                <span
                  v-if="item.record.manifest.theme?.enabled"
                  class="rounded bg-emerald-500/10 px-1.5 py-0.5 text-xs font-bold text-emerald-700 dark:text-emerald-300"
                >
                  面板主题
                </span>
                <span
                  v-if="
                    item.record.manifest.runtime_permissions.includes(
                      'network_outbound',
                    )
                  "
                  class="rounded bg-amber-500/10 px-1.5 py-0.5 text-xs font-bold text-amber-700 dark:text-amber-300"
                >
                  Web 出站
                </span>
                <span
                  v-if="
                    item.record.manifest.runtime_permissions.includes(
                      'network_outbound_all_ports',
                    )
                  "
                  class="rounded bg-rose-500/10 px-1.5 py-0.5 text-xs font-bold text-rose-700 dark:text-rose-300"
                >
                  任意端口出站
                </span>
                <span
                  v-if="item.record.source === 'builtin'"
                  class="rounded bg-blue-500/10 px-1.5 py-0.5 text-xs font-bold text-blue-600 dark:text-blue-300"
                >
                  内置
                </span>
              </div>
              <p class="mt-1 truncate text-xs text-secondary">
                {{ item.record.manifest.id }} · v{{
                  item.record.manifest.version
                }}
              </p>
              <p
                v-if="item.record.manifest.description"
                class="extension-description"
                :title="item.record.manifest.description"
              >
                {{ item.record.manifest.description }}
              </p>
            </div>
            <div class="extension-runtime">
              <span
                class="inline-flex rounded bg-subtle px-2 py-0.5 font-mono text-xs font-medium text-secondary"
              >
                {{ item.record.manifest.runtime }}
              </span>
            </div>
            <div class="extension-health">
              <div
                class="flex items-center gap-1.5 text-xs font-medium"
                :class="healthTone(pluginHealthReport(item))"
              >
                <span class="h-1.5 w-1.5 rounded-full bg-current"></span>
                {{ healthText(pluginHealthReport(item)) }}
              </div>
            </div>
            <div class="extension-row-actions">
              <el-switch
                v-if="item.record.source !== 'builtin'"
                :model-value="item.record.enabled"
                size="small"
                :loading="busyPlugin === item.record.manifest.id"
                :aria-label="`启用扩展 ${item.record.manifest.name}`"
                @change="togglePlugin(item)"
              />
              <button
                v-if="item.record.manifest.ui?.enabled && item.record.enabled"
                type="button"
                class="accent-subtle h-11 rounded-md px-3 text-xs font-bold transition-[filter,box-shadow] duration-200 hover:brightness-95 focus-visible:ring-2 focus-visible:ring-primary/25 md:h-8 md:px-2.5"
                @click="openPluginApp(item)"
              >
                打开
              </button>
              <el-dropdown
                v-if="item.record.source !== 'builtin'"
                trigger="click"
                @command="handlePluginCommand($event, item)"
              >
                <button
                  type="button"
                  class="h-11 w-11 rounded-md text-secondary flex-center transition-colors hover:bg-soft hover:text-default md:h-8 md:w-8"
                  title="更多操作"
                  :aria-label="`扩展操作 ${item.record.manifest.name}`"
                >
                  <span class="i-ep-more-filled"></span>
                </button>
                <template #dropdown>
                  <el-dropdown-menu>
                    <el-dropdown-item command="path-update"
                      >路径更新</el-dropdown-item
                    >
                    <el-dropdown-item command="upload-update"
                      >上传更新</el-dropdown-item
                    >
                    <el-dropdown-item command="history"
                      >版本历史</el-dropdown-item
                    >
                    <el-dropdown-item divided command="uninstall">
                      <span class="text-rose-600">卸载</span>
                    </el-dropdown-item>
                  </el-dropdown-menu>
                </template>
              </el-dropdown>
            </div>
          </article>
        </div>
      </section>

      <section v-else-if="activeView === 'themes'" class="space-y-3">
        <div
          class="flex flex-wrap items-center justify-between gap-3 border-b border-light pb-3"
        >
          <div>
            <h2 class="m-0 text-[13px] font-bold text-default">面板外观</h2>
          </div>
          <el-button
            v-if="pluginThemes.activeThemeId"
            size="small"
            @click="pluginThemes.setActiveTheme(null)"
          >
            恢复默认主题
          </el-button>
        </div>

        <div
          v-if="pluginThemes.loading"
          class="h-40 flex-center text-[12px] font-semibold text-muted"
        >
          正在读取主题...
        </div>
        <div
          v-else-if="!pluginThemes.themes.length"
          class="h-44 flex flex-col items-center justify-center gap-2 text-muted"
        >
          <span class="i-carbon-color-palette text-[24px]"></span>
          <span class="text-[12px] font-semibold">暂无已启用主题扩展</span>
        </div>
        <div v-else class="grid gap-3 md:grid-cols-2">
          <article
            v-for="theme in pluginThemes.themes"
            :key="theme.plugin_id"
            class="border p-3 transition-colors"
            :class="
              pluginThemes.activeThemeId === theme.plugin_id
                ? 'border-primary bg-soft/50'
                : 'border-light bg-card'
            "
          >
            <div class="flex items-start gap-3">
              <div
                class="grid h-11 w-11 shrink-0 grid-cols-2 overflow-hidden rounded-md border border-light"
              >
                <span
                  v-for="color in themeSwatches(theme)"
                  :key="color"
                  :style="{ backgroundColor: color }"
                ></span>
              </div>
              <div class="min-w-0 flex-1">
                <div class="flex flex-wrap items-center gap-2">
                  <h3 class="m-0 truncate text-[12px] font-bold text-default">
                    {{ theme.name }}
                  </h3>
                  <span
                    v-if="pluginThemes.activeThemeId === theme.plugin_id"
                    class="accent-subtle rounded px-1.5 py-0.5 text-xs font-bold"
                    >使用中</span
                  >
                </div>
                <p class="mt-1 line-clamp-2 text-xs leading-4 text-muted">
                  {{ theme.description }}
                </p>
                <div class="mt-1 font-mono text-xs text-muted">
                  {{ theme.plugin_id }} · v{{ theme.version }}
                </div>
              </div>
            </div>
            <div class="mt-3 flex justify-end">
              <el-button
                size="small"
                :type="
                  pluginThemes.activeThemeId === theme.plugin_id
                    ? 'default'
                    : 'primary'
                "
                :disabled="pluginThemes.activeThemeId === theme.plugin_id"
                @click="pluginThemes.setActiveTheme(theme.plugin_id)"
              >
                {{
                  pluginThemes.activeThemeId === theme.plugin_id
                    ? "已应用"
                    : "应用主题"
                }}
              </el-button>
            </div>
          </article>
        </div>
      </section>

      <section v-else class="space-y-3">
        <div class="flex flex-wrap items-center gap-2">
          <el-select
            v-model="market.selectedUrl"
            class="w-full min-w-0 flex-1 md:min-w-[260px]"
            placeholder="选择插件发布源"
            filterable
          >
            <el-option
              v-for="source in market.sources"
              :key="source.url"
              :label="`${source.name || source.url}${source.enabled ? '' : '（停用）'}`"
              :value="source.url"
            />
          </el-select>
          <el-button :loading="market.loading" @click="loadMarket">
            <span class="i-ep-download mr-1.5"></span>加载目录
          </el-button>
          <el-button
            :loading="market.updatesLoading"
            @click="checkMarketUpdates"
          >
            <span class="i-ep-refresh mr-1.5"></span>检查更新
          </el-button>
        </div>

        <div
          v-if="marketVisibleUpdates.length"
          class="overflow-hidden rounded-md border border-amber-300/60 bg-amber-50/60 dark:border-amber-700/50 dark:bg-amber-950/15"
        >
          <div
            class="border-b border-amber-300/50 px-3 py-2 text-xs font-bold text-amber-800 dark:border-amber-700/40 dark:text-amber-200"
          >
            {{ marketVisibleUpdates.length }} 个扩展可更新
          </div>
          <div
            v-for="update in marketVisibleUpdates"
            :key="`${update.source_url}:${update.plugin_id}`"
            class="flex flex-wrap items-center gap-3 border-b border-amber-200/60 px-3 py-2.5 last:border-b-0 dark:border-amber-800/40"
          >
            <div class="min-w-0 flex-1">
              <div class="text-[12px] font-bold text-default">
                {{ update.entry.name }}
              </div>
              <div class="mt-0.5 text-xs text-muted">
                v{{ update.installed_version }} → v{{
                  update.available_version
                }}
                · {{ update.source_name }}
              </div>
            </div>
            <el-button
              size="small"
              type="warning"
              @click="installFromMarket(update.entry, update.source_url)"
              >更新</el-button
            >
          </div>
        </div>

        <div
          v-if="market.loading"
          class="h-40 flex-center text-[12px] font-semibold text-muted"
        >
          正在读取插件目录...
        </div>
        <div
          v-else-if="!market.index"
          class="h-40 flex-center text-[12px] font-semibold text-muted"
        >
          请选择发布源并加载目录
        </div>
        <div
          v-else-if="marketVisiblePlugins.length === 0"
          class="h-40 flex-center text-[12px] font-semibold text-muted"
        >
          没有符合条件的市场扩展
        </div>
        <div
          v-else
          class="overflow-hidden rounded-md border border-light bg-card"
        >
          <article
            v-for="entry in marketVisiblePlugins"
            :key="entry.id"
            class="flex flex-wrap items-center gap-3 border-b border-light px-3 py-3 last:border-b-0 transition-colors hover:bg-soft/45"
          >
            <div
              class="h-10 w-10 shrink-0 rounded-md bg-soft text-primary flex-center"
            >
              <span :class="marketIcon()" class="text-[17px]"></span>
            </div>
            <div class="min-w-0 flex-1 md:min-w-[200px]">
              <div class="flex flex-wrap items-center gap-2">
                <h2 class="m-0 text-[13px] font-bold text-default">
                  {{ entry.name }}
                </h2>
                <span
                  class="rounded px-1.5 py-0.5 text-xs font-bold"
                  :class="
                    marketEntryIsSigned(entry)
                      ? 'bg-emerald-500/10 text-emerald-600 dark:text-emerald-300'
                      : 'bg-amber-500/10 text-amber-600 dark:text-amber-300'
                  "
                >
                  {{ marketEntryIsSigned(entry) ? "已签名" : "未签名" }}
                </span>
              </div>
              <p class="mt-1 truncate text-xs text-muted">
                {{ entry.description || entry.id }}
              </p>
            </div>
            <div class="min-w-0 text-right md:min-w-[100px] md:text-left">
              <div class="text-xs font-semibold text-muted">版本</div>
              <div class="mt-1 font-mono text-xs font-bold text-secondary">
                v{{ entry.version }}
              </div>
            </div>
            <div class="ml-auto">
              <el-button
                size="small"
                type="primary"
                @click="installFromMarket(entry)"
              >
                {{ installedVersion(entry) ? "更新" : "安装" }}
              </el-button>
            </div>
          </article>
        </div>
      </section>

      <footer class="collection-status">
        <span>{{ allPlugins.length }} 个扩展 · {{ enabledCount }} 个已启用</span
        ><span v-if="market.updates.length"
          >{{ market.updates.length }} 个可用更新</span
        >
      </footer>
    </div>
    <ExtensionManagerDialogs :manager="extensionManager" />
  </div>
</template>

<script setup lang="ts">
import { useExtensionManager } from "../composables/useExtensionManager";
import ExtensionManagerDialogs from "./ExtensionManagerDialogs.vue";

const extensionManager = useExtensionManager();
const {
  views,
  installMethodOptions,
  router,
  appStore,
  workspace,
  pluginApps,
  pluginThemes,
  activeView,
  searchQuery,
  statusFilter,
  loading,
  loadError,
  busyPlugin,
  installedPluginRecords,
  pluginHealth,
  marketSourcesDialogVisible,
  market,
  installDialog,
  historyDialog,
  impactDialog,
  allPlugins,
  capabilityLabel,
  visibleCapabilities,
  normalizedSearch,
  visiblePlugins,
  marketVisiblePlugins,
  marketVisibleUpdates,
  enabledCount,
  themeSwatches,
  healthByPlugin,
  pluginHealthReport,
  pluginIcon,
  marketIcon,
  marketEntryIsSigned,
  healthText,
  healthTone,
  formatTime,
  loadPlugins,
  loadMarketSources,
  loadAll,
  addMarketSource,
  removeMarketSource,
  saveMarketSources,
  loadMarket,
  checkMarketUpdates,
  installedVersion,
  confirmPreview,
  resolveImpactPreview,
  handleImpactDialogVisible,
  openInstall,
  openUpdate,
  handleInstallFile,
  uploadForm,
  submitInstallDialog,
  togglePlugin,
  removePlugin,
  handlePluginCommand,
  openHistory,
  rollbackVersion,
  installFromMarket,
  openPluginApp,
  uploading,
  uploadProgress,
  uploadLoadedBytes,
  uploadTotalBytes,
  formatFileSize,
  cancelPluginUpload,
  closeInstallDialog,
  handleInstallDialogVisible,
} = extensionManager;
</script>

<style scoped>
.extension-content {
  container: extension-list / inline-size;
}

.extension-manager {
  display: flex;
  flex-direction: column;
  flex: 1;
  min-width: 0;
  min-height: 0;
  height: 100%;
}
.extension-content > section {
  flex: 1;
  min-height: 0;
  overflow-y: auto;
}
.extension-toolbar > .collection-search {
  min-width: 130px;
}
.extension-toolbar .collection-filter-bar :deep(.el-select) {
  flex-basis: 120px;
  width: 120px;
}
.extension-toolbar .segmented-tabs__item {
  font-size: 12px;
}
.extension-installed-list {
  background: var(--bg-card);
}
.extension-row {
  display: grid;
  grid-template-columns: 44px minmax(0, 1fr) 110px 110px auto;
  align-items: center;
  gap: 12px;
  padding: 16px;
  border-bottom: 1px solid var(--border-light);
}
.extension-row:hover {
  background: var(--bg-subtle);
}
.extension-description {
  margin: 5px 0 0;
  color: var(--text-secondary);
  font-size: 12px;
  line-height: 1.5;
  overflow-wrap: anywhere;
}
.extension-main {
  min-width: 0;
}
.extension-runtime {
  color: var(--text-secondary);
}
.extension-row-actions {
  display: flex;
  align-items: center;
  justify-content: flex-end;
  gap: 8px;
}
.extension-health {
  min-width: 0;
}
@media (max-width: 1100px) {
  .extension-row {
    grid-template-columns: 44px minmax(0, 1fr) auto;
  }
  .extension-runtime {
    display: none;
  }
  .extension-main {
    grid-column: 2;
  }
  .extension-health {
    grid-column: 2;
    display: flex;
    align-items: center;
    flex-wrap: wrap;
    gap: 6px;
  }
  .extension-health > div {
    margin: 0;
  }
  .extension-row-actions {
    grid-column: 3;
    grid-row: 1 / span 2;
  }
}
@media (max-width: 768px) {
  .extension-toolbar .collection-search {
    min-width: 0;
  }
  .extension-toolbar .collection-actions {
    gap: 0;
  }
  .extension-toolbar .is-primary {
    padding-inline: 8px;
  }
  .extension-row {
    gap: 8px;
    padding: 12px;
  }
  .extension-row > :first-child {
    align-self: start;
  }
  .extension-health {
    font-size: 12px;
  }
  .extension-row-actions {
    gap: 4px;
  }
}

@container extension-list (max-width:900px) {
  .extension-row {
    grid-template-columns: 44px minmax(0, 1fr) auto;
  }
  .extension-runtime {
    display: none;
  }
  .extension-main {
    grid-column: 2;
  }
  .extension-health {
    grid-column: 2;
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: 6px;
  }
  .extension-health > div {
    margin: 0;
  }
  .extension-row-actions {
    grid-column: 3;
    grid-row: 1 / span 2;
  }
}
</style>
