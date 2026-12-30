<template>
  <div class="collection-workspace variables-workspace">
    <h1 class="sr-only">环境变量</h1>
    <VariablePageToolbar
      :active-tab="activeTab"
      :search-query="searchQuery"
      :loading="loading"
      :tasks="tasks"
      :scoped-task-id="scopedTaskId"
      @create="handleCreate"
      @export="handleExport"
      @import="handleImport"
      @search-input="handleVariableSearchInput"
      @select-scope="selectVariableScope"
      @select-task="selectVariableTask"
    />
    <section class="collection-panel" aria-label="环境变量工作区">
      <BulkActionBar
        v-if="!appStore.isMobile"
        :count="selectedIds.length"
        :show-select-all="true"
        :is-all-selected="
          selectedIds.length === variables.length && variables.length > 0
        "
        @cancel="clearSelection"
        @delete="handleBulkDelete"
        @select-all="handleSelectAll"
        ><template #actions
          ><div class="flex items-center gap-2">
            <el-button plain size="small" @click="handleBulkToggle(true)"
              >批量启用</el-button
            ><el-button plain size="small" @click="handleBulkToggle(false)"
              >批量停用</el-button
            >
          </div></template
        ></BulkActionBar
      >
      <MobileSelectionBar
        v-else
        :count="selectedIds.length"
        :actions="mobileSelectionActions"
        :is-all-selected="
          selectedIds.length === variables.length && variables.length > 0
        "
        @cancel="clearSelection"
        @select-all="handleSelectAll"
        @command="handleSelectionCommand"
      />
      <div
        v-if="loadError && !variables.length"
        class="collection-empty"
        role="alert"
      >
        <span class="i-ep-warning text-3xl text-muted" aria-hidden="true" />
        <h2>变量未能加载</h2>
        <p>{{ loadError }}</p>
        <button type="button" class="collection-button" @click="retryLoad">
          重新加载
        </button>
      </div>
      <template v-else>
        <div v-if="loadError" class="collection-load-error" role="alert">
          <span>{{ loadError }}</span
          ><button type="button" class="collection-button" @click="retryLoad">
            重试
          </button>
        </div>
        <VariableDesktopTable
          v-if="!appStore.isMobile"
          :active-tab="activeTab"
          :search-query="searchQuery"
          :variables="variables"
          :tasks="tasks"
          :selected-ids="selectedIds"
          :is-all-selected="
            selectedIds.length === variables.length && variables.length > 0
          "
          :loading="loading"
          :has-more="hasMore"
          :get-task-names="getTaskNames"
          :is-value-copied="isValueCopied"
          :is-value-loading="isValueLoading"
          :is-value-visible="isValueVisible"
          @load-more="loadMore"
          @select-all="handleSelectAll"
          @selection-change="updateSelection"
          @filter-task="selectVariableTask"
          @toggle-value="toggleValueVisibility"
          @copy-value="copyValue"
          @status-change="handleCardStatusChange"
          @edit="handleEdit"
          @delete="handleDelete"
        />
        <VariableListPanel
          v-else
          :drag-over-index="dragOverIndex"
          :get-task-names="getTaskNames"
          :has-more="hasMore"
          :is-mobile="appStore.isMobile"
          :is-value-loading="isValueLoading"
          :is-value-visible="isValueVisible"
          :loading="loading"
          :search-query="searchQuery"
          :selected-ids="selectedIds"
          :touch-drag-index="touchDragIndex"
          :variables="variables"
          @card-click="handleVariableCardClick"
          @copy-value="copyValue"
          @delete="handleDelete"
          @drag-end="handleDragEnd"
          @drag-over="handleDragOver"
          @drag-start="handleDragStart"
          @drop="handleDrop"
          @edit="handleEdit"
          @load-more="loadMore"
          @selection-change="toggleMobileSelection"
          @status-change="handleCardStatusChange"
          @toggle-value="toggleValueVisibility"
          @touch-end="handleTouchEnd"
          @touch-move="handleTouchMove"
          @touch-start="handleTouchStart"
        />
      </template>
      <footer class="collection-status">
        <span>{{ variables.length }} / {{ total }} 个变量</span>
      </footer>
    </section>
    <VariableFormDialog
      v-model:visible="dialogVisible"
      :active-tab="activeTab"
      :editing-id="editingId"
      :form="form"
      :is-mobile="appStore.isMobile"
      :rules="rules"
      :submitting="submitting"
      :tasks="tasks"
      @submit="submitForm"
    />
  </div>
</template>

<script setup lang="ts">
import { computed, ref } from "vue";
import MobileSelectionBar from "@/components/common/MobileSelectionBar.vue";
import { useMobileBackCloseAction } from "@/composables/useMobileBackCloseAction";
import { useRoute, useRouter } from "vue-router";
import { useAppStore } from "../../stores/app";
import { useHaptics } from "../../composables/useHaptics";
import { useVariableForm } from "../../composables/useVariableForm";
import { useVariableImportExport } from "../../composables/useVariableImportExport";
import { useVariableMutations } from "../../composables/useVariableMutations";
import {
  useVariablePageData,
  type VariablePageRow,
} from "../../composables/useVariablePageData";
import { useVariablePageSelection } from "../../composables/useVariablePageSelection";
import { useVariableReorder } from "../../composables/useVariableReorder";
import { useVariableValueVisibility } from "../../composables/useVariableValueVisibility";
import * as variableApi from "../../api/variable";
import BulkActionBar from "../../components/common/BulkActionBar.vue";
import VariableDesktopTable from "../../components/variables/VariableDesktopTable.vue";
import VariableFormDialog from "../../components/variables/VariableFormDialog.vue";
import VariableListPanel from "../../components/variables/VariableListPanel.vue";
import VariablePageToolbar from "../../components/variables/VariablePageToolbar.vue";

const appStore = useAppStore();
const haptics = useHaptics();
const route = useRoute();
const router = useRouter();

const variables = ref<VariablePageRow[]>([]);
const valueCache = new Map<number, string>();
let resetValueVisibility = () => {};

const invalidateSensitiveValues = () => {
  valueCache.clear();
  resetValueVisibility();
};

const resolveVariableValue = async (id: number) => {
  const cached = valueCache.get(id);
  if (cached !== undefined) return cached;

  const response = await variableApi.getVariableValue(id);
  const value = response.data.value;
  valueCache.set(id, value);
  const row = variables.value.find((item) => item.id === id);
  if (row) row.value = value;
  return value;
};

const {
  clearSelection,
  handleCardClick,
  handleSelectAll,
  selectedIds,
  toggleMobileSelection,
  updateSelection,
} = useVariablePageSelection({
  haptics,
  variables,
});

const {
  activeTab,
  currentPage,
  getScopedTaskId,
  getTaskNames,
  handleSearch,
  handleTabChange,
  hasMore,
  loadData,
  loading,
  loadError,
  total,
  retryLoad,
  loadMore,
  searchQuery,
  tasks,
} = useVariablePageData({
  clearSelection,
  haptics,
  onReset: invalidateSensitiveValues,
  variables,
});

const valueVisibility = useVariableValueVisibility({
  haptics,
  resolveValue: resolveVariableValue,
});
const {
  copyValue,
  isValueCopied,
  isValueLoading,
  isValueVisible,
  toggleValueVisibility,
} = valueVisibility;
resetValueVisibility = valueVisibility.resetValueVisibility;

const reloadWithSecretsInvalidated = () => {
  invalidateSensitiveValues();
  return loadData();
};

const { handleExport, handleImport } = useVariableImportExport({
  activeTab,
  getScopedTaskId,
  reload: reloadWithSecretsInvalidated,
});

const {
  dialogVisible,
  editingId,
  form,
  handleCreate: openVariableForm,
  handleEdit,
  rules,
  submitForm,
  submitting,
} = useVariableForm({
  activeTab,
  haptics,
  reload: reloadWithSecretsInvalidated,
});

const { handleBulkDelete, handleBulkToggle, handleDelete, handleStatusChange } =
  useVariableMutations({
    getScopedTaskId,
    haptics,
    reload: reloadWithSecretsInvalidated,
    selectedIds,
    variables,
  });

const handleCreate = () => {
  openVariableForm();
  const taskId = getScopedTaskId();
  if (taskId) form.scope_ids = [taskId];
};

const handleCardStatusChange = (row: VariablePageRow, value: unknown) => {
  row.enabled = !!value;
  handleStatusChange(row, value);
};

const handleVariableCardClick = (row: VariablePageRow) => {
  if (selectedIds.value.length > 0) {
    handleCardClick(row);
    return;
  }
  handleEdit(row);
};

const handleVariableSearchInput = (value: string | number) => {
  searchQuery.value = String(value);
  handleSearch();
};

const scopedTaskId = computed(() => getScopedTaskId());
const selectVariableTask = async (taskId?: number | null) => {
  const query = { ...route.query };
  if (taskId) query.scope_id = String(taskId);
  else delete query.scope_id;
  await router.replace({ query });
};
const selectVariableScope = async (scope: "Script" | "Global") => {
  if (activeTab.value === scope) return;
  activeTab.value = scope;
  if (route.query.scope_id) await selectVariableTask(null);
  else handleTabChange();
};

const {
  dragOverIndex,
  handleDragEnd,
  handleDragOver,
  handleDragStart,
  handleDrop,
  handleTouchEnd,
  handleTouchMove,
  handleTouchStart,
  touchDragIndex,
} = useVariableReorder({
  activeTab,
  getScopedTaskId,
  hasMore,
  haptics,
  searchQuery,
  variables,
});

const mobileSelectionActions = [
  { command: "enable", label: "启用", icon: "i-ep-check" },
  { command: "disable", label: "禁用", icon: "i-ep-close" },
  { command: "delete", label: "删除", icon: "i-ep-delete", danger: true },
];
const handleSelectionCommand = (command: string) => {
  if (command === "enable") void handleBulkToggle(true);
  else if (command === "disable") void handleBulkToggle(false);
  else if (command === "delete") void handleBulkDelete();
};
useMobileBackCloseAction({
  appStore,
  visible: computed(() => selectedIds.value.length > 0),
  close: clearSelection,
});
useMobileBackCloseAction({
  appStore,
  visible: dialogVisible,
  close: () => {
    if (submitting.value) return false;
    dialogVisible.value = false;
  },
});
</script>
