<template>
  <div
    class="repo-list min-h-0 flex-1 overflow-y-auto custom-scrollbar"
    aria-label="仓库列表"
    v-loading="loading"
  >
    <div v-if="!repos.length && !loading" class="collection-empty">
      <span class="i-ep-share text-3xl text-muted" />
      <h2>{{ searchQuery ? "没有匹配的仓库" : "还没有 Git 仓库" }}</h2>
      <p>
        {{
          searchQuery
            ? "换个关键词，或清空搜索。"
            : "添加一个仓库，同步脚本后再选择要导入的任务。"
        }}
      </p>
    </div>
    <article
      v-for="row in repos"
      :key="row.id"
      class="repo-row"
      :data-repo-id="row.id"
    >
      <div class="repo-icon"><span class="i-ep-share" /></div>
      <div class="repo-identity">
        <h2>
          {{ row.name }}<span class="repo-branch">{{ row.branch }}</span>
        </h2>
        <p class="repo-url" :title="row.repo_url">{{ row.repo_url }}</p>
        <div class="repo-meta">
          <span class="inline-flex items-center gap-1.5"
            ><span
              class="h-1.5 w-1.5 rounded-full"
              :class="getStatusColor(row.last_sync_status)"
            />{{ statusLabel(row.last_sync_status) }}</span
          ><span>{{
            row.last_sync_at ? formatDate(row.last_sync_at) : "还未同步"
          }}</span
          ><span v-if="row.auto_sync">自动同步</span>
        </div>
        <p v-if="row.last_sync_message" class="repo-message">
          {{ row.last_sync_message }}
        </p>
      </div>
      <div class="repo-actions">
        <button
          type="button"
          class="collection-button"
          :disabled="syncingId === row.id"
          :aria-label="`同步仓库 ${row.name}`"
          @click="emit('sync', row)"
        >
          <span
            class="i-ep-refresh"
            :class="{ 'animate-spin': syncingId === row.id }"
          />{{ syncingId === row.id ? "同步中…" : "同步" }}</button
        ><el-dropdown trigger="click" @command="handleCommand($event, row)"
          ><button
            type="button"
            class="collection-icon-button"
            :aria-label="`更多仓库操作 ${row.name}`"
          >
            <span class="i-ep-more-filled" /></button
          ><template #dropdown
            ><el-dropdown-menu class="modern-dropdown"
              ><el-dropdown-item command="browse"
                ><span class="i-ep-folder mr-2" />浏览文件</el-dropdown-item
              ><el-dropdown-item command="scan"
                ><span
                  class="i-ep-magic-stick mr-2"
                />扫描并导入任务</el-dropdown-item
              ><el-dropdown-item command="edit"
                ><span class="i-ep-edit mr-2" />编辑仓库</el-dropdown-item
              ><el-dropdown-item command="delete" divided
                ><span class="i-ep-delete mr-2" />删除仓库</el-dropdown-item
              ></el-dropdown-menu
            ></template
          ></el-dropdown
        >
      </div>
    </article>
  </div>
</template>
<script setup lang="ts">
import type { GitRepo } from "@/api/git";
import { formatDate } from "@/utils/format";

withDefaults(
  defineProps<{
    getStatusColor: (status: string | null) => string;
    isMobile: boolean;
    loading: boolean;
    repos: GitRepo[];
    syncingId: number | null;
    searchQuery?: string;
  }>(),
  { searchQuery: "" },
);

const emit = defineEmits<{
  (e: "browse", row: GitRepo): void;
  (e: "delete", row: GitRepo): void;
  (e: "edit", row: GitRepo): void;
  (e: "scan", row: GitRepo): void;
  (e: "sync", row: GitRepo): void;
}>();

const statusLabel = (status: string | null) => {
  if (!status) return "尚未同步";
  const normalized = status.toLowerCase();
  if (normalized === "success") return "同步成功";
  if (normalized === "failed" || normalized === "error") return "同步失败";
  if (normalized === "syncing" || normalized === "running") return "同步中";
  return status;
};
const handleCommand = (command: unknown, row: GitRepo) => {
  if (command === "browse") emit("browse", row);
  else if (command === "scan") emit("scan", row);
  else if (command === "edit") emit("edit", row);
  else if (command === "delete") emit("delete", row);
};
</script>
<style scoped>
.repo-row {
  display: flex;
  align-items: center;
  gap: 16px;
  min-width: 0;
  padding: 16px;
  border-bottom: 1px solid var(--border-light);
}
.repo-row:hover {
  background: var(--bg-subtle);
}
.repo-icon {
  display: flex;
  align-items: center;
  justify-content: center;
  width: 40px;
  height: 40px;
  flex-shrink: 0;
  background: var(--bg-soft);
  border-radius: 6px;
  color: var(--text-secondary);
  font-size: 20px;
}
.repo-identity {
  flex: 1;
  min-width: 0;
}
.repo-identity h2 {
  display: flex;
  flex-wrap: wrap;
  align-items: center;
  gap: 8px;
  margin: 0;
  color: var(--text-default);
  font-size: 14px;
  font-weight: 600;
}
.repo-branch {
  color: var(--text-secondary);
  font: 12px var(--font-mono);
  padding: 3px 6px;
  border-radius: 4px;
  background: var(--bg-subtle);
}
.repo-url {
  margin: 6px 0;
  overflow: hidden;
  text-overflow: ellipsis;
  white-space: nowrap;
  color: var(--text-secondary);
  font-size: 12px;
}
.repo-meta {
  display: flex;
  flex-wrap: wrap;
  gap: 12px;
  font-size: 12px;
  color: var(--text-secondary);
}
.repo-message {
  margin: 6px 0 0;
  font-size: 12px;
  color: var(--text-secondary);
  overflow-wrap: anywhere;
}
.repo-actions {
  display: flex;
  align-items: center;
  gap: 4px;
  flex-shrink: 0;
}
@media (max-width: 768px) {
  .repo-row {
    flex-wrap: wrap;
    gap: 12px;
  }
  .repo-icon {
    align-self: flex-start;
  }
  .repo-identity {
    flex-basis: calc(100% - 56px);
  }
  .repo-actions {
    margin-left: 52px;
  }
}
</style>
