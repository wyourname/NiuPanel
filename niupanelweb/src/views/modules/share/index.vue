<template>
  <div class="collection-workspace share-workspace">
    <h1 class="sr-only">分享中心</h1>
    <SharePageHeader
      v-model:active-tab="activeTab"
      v-model:search-query="marketQuery"
      :is-mobile="appStore.isMobile"
      @open-import="importDialogVisible = true"
      @open-sources="marketSourceDialogVisible = true"
    />
    <section class="collection-panel" aria-label="分享资源">
      <div v-if="activeTab === 'market'" class="min-h-0 flex-1 overflow-hidden">
        <ShareMarketTable
          :data="filteredMarketScripts"
          :search-query="marketQuery"
          :loading="loadingMarket"
          :error="marketError"
          @retry="fetchMarketScripts"
          @install="handleInstallFromMarket"
          @open-sources="marketSourceDialogVisible = true"
        />
      </div>
      <div
        v-else-if="activeTab === 'import'"
        class="min-h-0 flex-1 overflow-hidden"
      >
        <ShareImportHistory ref="historyRef" @update="handleReimport" />
      </div>
      <div v-else class="flex min-h-0 flex-1 flex-col overflow-hidden">
        <ShareStationPanel
          :config-form="configForm"
          :is-mobile="appStore.isMobile"
          :loading-list="loadingList"
          :on-refresh="fetchStationList"
          :saving-config="savingConfig"
          :station-list="stationList"
          :station-stats="stationStats"
          @configure="showStationConfig"
          @copy-link="copyLink"
          @delete="handleDelete"
          @edit="openEditDialog"
          @save-config="handleSaveConfig"
          @update-content="handleUpdateContent"
        />
      </div>
    </section>
    <MarketSourceDialog
      v-model="marketSourceDialogVisible"
      @update-scripts="fetchMarketScripts"
    />

    <ShareEditDialog
      v-model="editDialogVisible"
      :share="currentShare"
      @success="fetchStationList"
    />

    <ShareImportDialog
      ref="importDialogRef"
      v-model="importDialogVisible"
      @success="handleImportSuccess"
    />
  </div>
</template>

<script setup lang="ts">
import { computed, ref, watch, onMounted } from "vue";
import { useAppStore } from "../../../stores/app";

import ShareEditDialog from "./components/ShareEditDialog.vue";
import ShareImportHistory from "./components/ShareImportHistory.vue";
import ShareImportDialog from "./components/ShareImportDialog.vue";
import ShareMarketTable from "./components/ShareMarketTable.vue";
import MarketSourceDialog from "./components/MarketSourceDialog.vue";
import SharePageHeader from "./components/SharePageHeader.vue";
import ShareStationPanel from "./components/ShareStationPanel.vue";
import { useShareMarket } from "./composables/useShareMarket";
import { useShareStationManagement } from "./composables/useShareStationManagement";

const appStore = useAppStore();
const marketQuery = ref("");
const filteredMarketScripts = computed(() => {
  const query = marketQuery.value.trim().toLowerCase();
  return marketScripts.value.filter((item) =>
    `${item.script.name} ${item.script.description || ""} ${item.source_name} ${(item.script.tags || []).join(" ")}`
      .toLowerCase()
      .includes(query),
  );
});

type ShareTab = "market" | "import" | "manage";

const activeTab = ref<ShareTab>("market");

type ShareImportWizardExpose = {
  setImportUrl: (url: string, isReimport: boolean) => void;
};

type ShareImportHistoryExpose = {
  refresh: () => void;
};

// Refs
const importDialogRef = ref<ShareImportWizardExpose | null>(null);
const historyRef = ref<ShareImportHistoryExpose | null>(null);
const importDialogVisible = ref(false);
const marketSourceDialogVisible = ref(false);

const { fetchMarketScripts, loadingMarket, marketScripts, marketError } =
  useShareMarket();

const handleInstallFromMarket = (url: string) => {
  importDialogVisible.value = true;
  setTimeout(() => {
    importDialogRef.value?.setImportUrl(url, false);
  }, 200);
};

const {
  configForm,
  copyLink,
  currentShare,
  editDialogVisible,
  fetchStationList,
  handleDelete,
  handleSaveConfig,
  handleUpdateContent,
  loadingList,
  openEditDialog,
  savingConfig,
  showStationConfig,
  stationList,
  stationStats,
} = useShareStationManagement();

// Import Actions
const handleImportSuccess = () => {
  importDialogVisible.value = false;
  if (historyRef.value) historyRef.value.refresh();
};

const handleReimport = (url: string) => {
  importDialogVisible.value = true;
  setTimeout(() => {
    importDialogRef.value?.setImportUrl(url, true);
  }, 200);
};

watch(activeTab, (val) => {
  if (val === "market") fetchMarketScripts();
  if (val === "manage") fetchStationList();
  if (val === "import" && historyRef.value) historyRef.value.refresh();
});
onMounted(() => {
  if (activeTab.value === "market") fetchMarketScripts();
  if (activeTab.value === "manage") fetchStationList();
});
</script>
