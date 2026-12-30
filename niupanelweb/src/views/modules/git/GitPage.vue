<template>
  <div class="collection-workspace git-workspace">
    <h1 class="sr-only">Git 仓库</h1>
    <header class="collection-toolbar" aria-label="仓库工具栏">
      <label class="collection-search"
        ><span class="i-ep-search" aria-hidden="true" /><input
          v-model="searchQuery"
          type="search"
          aria-label="搜索仓库名称、地址或分支"
          placeholder="搜索仓库、地址或分支"
      /></label>
      <div class="collection-actions">
        <button
          type="button"
          class="collection-icon-button"
          aria-label="刷新仓库"
          :disabled="loading"
          @click="loadData"
        >
          <span
            class="i-ep-refresh"
            :class="{ 'animate-spin': loading }"
          /></button
        ><button
          type="button"
          class="collection-button is-primary"
          @click="openCreate"
        >
          <span class="i-ep-plus" />添加仓库
        </button>
      </div>
    </header>
    <section class="collection-panel" aria-label="Git 仓库列表">
      <div
        v-if="loadError && !repos.length"
        class="collection-empty"
        role="alert"
      >
        <h2>仓库列表未能加载</h2>
        <p>{{ loadError }}</p>
        <button type="button" class="collection-button" @click="loadData">
          重新加载
        </button>
      </div>
      <div v-else-if="loadError" class="collection-load-error" role="alert">
        <span>{{ loadError }}</span
        ><button type="button" class="collection-button" @click="loadData">
          重试
        </button>
      </div>
      <GitRepoTable
        v-if="!loadError || repos.length"
        :get-status-color="getStatusColor"
        :is-mobile="appStore.isMobile"
        :loading="loading"
        :repos="filteredRepos"
        :search-query="searchQuery"
        :syncing-id="syncingId"
        @browse="openFileBrowser"
        @delete="handleDelete"
        @edit="handleEdit"
        @scan="openScan"
        @sync="handleSync"
      />
      <footer class="collection-status">
        <span>{{ filteredRepos.length }} / {{ repos.length }} 个仓库</span>
      </footer>
    </section>
    <GitRepoDialog
      v-model:form="form"
      v-model:visible="dialogVisible"
      :is-edit="isEdit"
      :rules="rules"
      :submitting="submitting"
      @submit="handleSubmit"
    />

    <GitFileBrowserDialog
      v-model:visible="fileDialogVisible"
      :files="currentFiles"
      :loading="filesLoading"
      :path-parts="pathParts"
      @file-click="handleFileClick"
      @navigate="navigateFiles"
    />

    <GitTaskImportDialog
      v-model:select-all="selectAll"
      v-model:visible="scanDialogVisible"
      :importing="importing"
      :scanning="scanning"
      :selected-count="selectedDiscoveredTasks.length"
      :tasks="discoveredTasks"
      @import="handleImport"
      @select-all-change="handleSelectAllChange"
      @selection-change="handleTaskSelectionChange"
    />
  </div>
</template>

<script setup lang="ts">
import { computed, onMounted, ref } from "vue";
import { useAppStore } from "../../../stores/app";
import GitFileBrowserDialog from "./components/GitFileBrowserDialog.vue";
import GitRepoDialog from "./components/GitRepoDialog.vue";
import GitRepoTable from "./components/GitRepoTable.vue";
import GitTaskImportDialog from "./components/GitTaskImportDialog.vue";
import { useGitFileBrowser } from "./composables/useGitFileBrowser";
import { useGitRepoForm } from "./composables/useGitRepoForm";
import { useGitRepos } from "./composables/useGitRepos";
import { useGitTaskImport } from "./composables/useGitTaskImport";

const appStore = useAppStore();
const searchQuery = ref("");
const filteredRepos = computed(() => {
  const query = searchQuery.value.trim().toLowerCase();
  return repos.value.filter((repo) =>
    `${repo.name} ${repo.repo_url} ${repo.branch}`
      .toLowerCase()
      .includes(query),
  );
});

const {
  getStatusColor,
  handleDelete,
  handleSync,
  loadData,
  loading,
  loadError,
  repos,
  syncingId,
} = useGitRepos();

const {
  dialogVisible,
  form,
  handleEdit,
  handleSubmit,
  isEdit,
  openCreate,
  rules,
  submitting,
} = useGitRepoForm({ onSaved: loadData });

const {
  currentFiles,
  fileDialogVisible,
  filesLoading,
  handleFileClick,
  navigateFiles,
  openFileBrowser,
  pathParts,
} = useGitFileBrowser();

const {
  discoveredTasks,
  handleImport,
  handleSelectAllChange,
  handleTaskSelectionChange,
  importing,
  openScan,
  scanDialogVisible,
  scanning,
  selectAll,
  selectedDiscoveredTasks,
} = useGitTaskImport();

onMounted(() => {
  void loadData();
});
</script>
