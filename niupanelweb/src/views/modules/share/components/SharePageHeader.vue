<template>
  <header
    class="collection-toolbar collection-toolbar--unified"
    aria-label="分享工具栏"
  >
    <label v-if="activeTab === 'market'" class="collection-search"
      ><span class="i-ep-search" aria-hidden="true" /><input
        :value="searchQuery"
        type="search"
        aria-label="搜索分享资源"
        placeholder="搜索脚本、说明或订阅源"
        @input="
          emit('update:searchQuery', ($event.target as HTMLInputElement).value)
        "
    /></label>
    <div class="collection-filter-bar">
      <div class="segmented-tabs" role="group" aria-label="分享分类">
        <button
          v-for="tab in tabs"
          :key="tab.value"
          type="button"
          class="segmented-tabs__item"
          :class="{ 'is-active': activeTab === tab.value }"
          :aria-pressed="activeTab === tab.value"
          @click="emit('update:activeTab', tab.value)"
        >
          <span :class="tab.icon" aria-hidden="true" />{{ tab.label }}
        </button>
      </div>
    </div>
    <div class="collection-actions">
      <button
        v-if="activeTab === 'market'"
        type="button"
        class="collection-icon-button"
        aria-label="订阅源管理"
        title="订阅源管理"
        @click="emit('open-sources')"
      >
        <span class="i-ep-connection" /></button
      ><button
        v-if="activeTab === 'import'"
        type="button"
        class="collection-button is-primary"
        @click="emit('open-import')"
      >
        <span class="i-ep-plus" />导入资源
      </button>
    </div>
  </header>
</template>
<script setup lang="ts">
type ShareTab = "market" | "import" | "manage";

defineProps<{
  activeTab: ShareTab;
  searchQuery: string;
  isMobile: boolean;
}>();

const emit = defineEmits<{
  (event: "open-import"): void;
  (event: "update:searchQuery", value: string): void;
  (event: "open-sources"): void;
  (event: "update:activeTab", tab: ShareTab): void;
}>();

const tabs: Array<{ label: string; value: ShareTab; icon: string }> = [
  { label: "脚本市场", value: "market", icon: "i-carbon-store" },
  { label: "导入记录", value: "import", icon: "i-ep-download" },
  {
    label: "云端资源",
    value: "manage",
    icon: "i-carbon-cloud-service-management",
  },
];
</script>
