<template>
  <div
    class="share-market-list h-full min-h-0 overflow-y-auto custom-scrollbar"
  >
    <div v-if="loading" class="p-5" role="status" aria-label="正在读取分享资源">
      <el-skeleton :rows="5" animated />
    </div>
    <div v-else-if="error" class="collection-empty" role="alert">
      <h2>分享资源未能加载</h2>
      <p>{{ error }}</p>
      <button type="button" class="collection-button" @click="$emit('retry')">
        重新加载
      </button>
    </div>
    <div v-else-if="!data.length" class="collection-empty">
      <span class="i-ep-document text-3xl text-muted" />
      <h2>{{ searchQuery ? "没有匹配的资源" : "当前还没有订阅资源" }}</h2>
      <p>
        {{
          searchQuery
            ? "换个关键词，或清空搜索。"
            : "添加订阅源后，可以在这里查看和选择脚本。"
        }}
      </p>
      <button
        v-if="!searchQuery"
        type="button"
        class="collection-button"
        @click="$emit('open-sources')"
      >
        管理订阅源
      </button>
    </div>
    <article
      v-for="item in data"
      :key="item.script.url"
      class="share-resource-row"
    >
      <span
        class="share-resource-icon"
        :class="item.script.icon || 'i-ep-document'"
      />
      <div class="share-resource-info">
        <div class="resource-name">
          <strong>{{ item.script.name }}</strong
          ><span class="text-xs text-secondary">v{{ item.script.version }}</span
          ><span
            v-if="item.script.is_encrypted"
            class="i-ep-lock text-secondary"
            title="加密资源"
          />
        </div>
        <p>{{ item.script.description || "该资源未提供说明" }}</p>
        <div class="resource-metadata">
          <span>{{ item.source_name }}</span
          ><span
            v-for="tag in (item.script.tags || []).slice(0, 3)"
            :key="tag"
            >{{ tag }}</span
          >
        </div>
      </div>
      <button
        type="button"
        class="collection-button is-primary"
        :aria-label="`安装 ${item.script.name}`"
        @click="$emit('install', item.script.url)"
      >
        安装
      </button>
    </article>
  </div>
</template>
<script setup lang="ts">
import type { MarketScriptAggregated } from "@/types";

withDefaults(
  defineProps<{
    data: MarketScriptAggregated[];
    loading: boolean;
    searchQuery?: string;
    error?: string;
  }>(),
  { searchQuery: "", error: "" },
);

defineEmits<{
  (event: "retry"): void;
  (event: "install", url: string): void;
  (event: "open-sources"): void;
}>();
</script>
<style scoped>
.share-resource-row {
  display: flex;
  align-items: center;
  gap: 16px;
  padding: 16px;
  border-bottom: 1px solid var(--border-light);
}
.share-resource-row:hover {
  background: var(--bg-subtle);
}
.share-resource-icon {
  flex-shrink: 0;
  color: var(--el-color-primary);
  font-size: 24px;
}
.share-resource-info {
  flex: 1;
  min-width: 0;
}
.resource-name {
  display: flex;
  align-items: center;
  flex-wrap: wrap;
  gap: 8px;
}
.resource-name strong {
  min-width: 0;
  overflow-wrap: anywhere;
  font-size: 14px;
  font-weight: 600;
}
.share-resource-info p {
  margin: 6px 0;
  color: var(--text-secondary);
  font-size: 12px;
  line-height: 1.6;
}
.resource-metadata {
  display: flex;
  flex-wrap: wrap;
  gap: 12px;
  color: var(--text-secondary);
  font-size: 12px;
}
@media (max-width: 768px) {
  .share-resource-row {
    align-items: flex-start;
    gap: 12px;
    padding: 16px 12px;
  }
}
</style>
