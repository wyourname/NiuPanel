<template>
  <section
    class="variable-table flex min-h-0 flex-1 flex-col"
    :class="{
      'is-global': isGlobalScope,
      'has-selection': selectedIds.length > 0,
    }"
    aria-label="变量列表"
  >
    <div class="variable-detail-grid variable-table-heading">
      <div class="variable-heading-identity">
        <button
          type="button"
          class="variable-check-btn"
          :disabled="!variables.length"
          :aria-pressed="isAllSelected"
          aria-label="全选变量"
          @click="emit('select-all')"
        >
          <span
            class="variable-checkbox"
            :class="{
              'is-checked': isAllSelected,
              'is-indeterminate':
                !isAllSelected &&
                selectedIds.length > 0 &&
                selectedIds.length < variables.length,
            }"
          >
            <span v-if="isAllSelected" class="i-ep-check text-[10px]" />
            <span
              v-else-if="selectedIds.length > 0"
              class="i-ep-minus text-[10px]"
            />
          </span>
        </button>
        <span>变量</span>
      </div>
      <span>值</span>
      <span v-if="!isGlobalScope" class="variable-assignment-column"
        >适用任务</span
      >
      <span class="variable-enabled-column text-center">启用</span>
      <span class="text-right pr-2">操作</span>
    </div>

    <div
      class="min-h-0 flex-1 overflow-y-auto custom-scrollbar"
      @scroll.passive="handleScroll"
    >
      <div
        v-if="loading && !variables.length"
        class="p-4"
        role="status"
        aria-label="正在加载变量"
      >
        <el-skeleton :rows="8" animated />
      </div>
      <div v-else-if="!variables.length" class="collection-empty">
        <span class="i-ep-key text-2xl text-muted" aria-hidden="true" />
        <h2>{{ searchQuery ? "没有匹配的变量" : "还没有变量" }}</h2>
      </div>

      <div
        v-for="row in variables"
        :key="row.id"
        class="variable-table-entry"
        :class="{
          'is-selected': selectedIds.includes(row.id),
          'is-disabled': !row.enabled,
        }"
        :data-variable-id="row.id"
      >
        <div class="variable-detail-grid variable-table-row">
          <div class="variable-identity-wrap">
            <button
              type="button"
              class="variable-check-btn"
              :aria-pressed="selectedIds.includes(row.id)"
              :aria-label="`选择变量 ${row.key}`"
              @click="
                emit('selection-change', row, !selectedIds.includes(row.id))
              "
            >
              <span
                class="variable-checkbox"
                :class="{ 'is-checked': selectedIds.includes(row.id) }"
              >
                <span
                  v-if="selectedIds.includes(row.id)"
                  class="i-ep-check text-[10px]"
                />
              </span>
            </button>
            <button
              type="button"
              class="variable-identity"
              :aria-label="`编辑变量 ${row.key}`"
              @click="emit('edit', row)"
            >
              <span class="variable-key-icon" aria-hidden="true">
                <span class="i-ep-key" />
              </span>
              <span class="variable-identity-text">
                <strong :title="row.key">{{ row.key }}</strong>
                <span
                  v-if="row.remarks"
                  class="variable-remark"
                  :title="row.remarks"
                  >{{ row.remarks }}</span
                >
                <span
                  v-if="!isGlobalScope"
                  class="variable-inline-assignment"
                  >{{ assignment(row) }}</span
                >
              </span>
            </button>
          </div>

          <div class="variable-value-cell">
            <button
              type="button"
              class="variable-value-trigger"
              :class="{ 'is-revealed': isValueVisible(row.id) }"
              :aria-label="`${isValueVisible(row.id) ? '隐藏' : '显示'}变量值 ${row.key}`"
              :title="isValueVisible(row.id) ? '点击隐藏' : '点击查看'"
              :disabled="isValueLoading(row.id)"
              @click="emit('toggle-value', row.id)"
            >
              <span
                v-if="isValueLoading(row.id)"
                class="i-ep-loading animate-spin text-xs text-primary"
                aria-hidden="true"
              />
              <span
                v-else
                :class="isValueVisible(row.id) ? 'i-ep-hide' : 'i-ep-view'"
                class="variable-value-eye"
                aria-hidden="true"
              />
              <span
                v-if="!isValueVisible(row.id)"
                class="variable-value-mask"
                aria-hidden="true"
                >••••••••</span
              >
              <span
                v-else-if="needsExpandedPreview(row.value)"
                class="variable-value-meta"
              >
                {{ expandedSummary(row.value) }}
              </span>
              <code
                v-else
                class="variable-value-inline"
                :title="row.value ?? ''"
                >{{ row.value || "（空）" }}</code
              >
            </button>
          </div>

          <div
            v-if="!isGlobalScope"
            class="variable-assignment-column variable-task-chips"
            :title="assignment(row)"
          >
            <template v-if="resolvedTaskTags(row).length">
              <button
                v-for="task in resolvedTaskTags(row).slice(0, 2)"
                :key="task.id"
                type="button"
                class="variable-task-chip"
                :title="`筛选任务：${task.name}`"
                @click="emit('filter-task', task.id)"
              >
                {{ task.name }}
              </button>
              <span
                v-if="resolvedTaskTags(row).length > 2"
                class="variable-task-more"
              >
                +{{ resolvedTaskTags(row).length - 2 }}
              </span>
            </template>
            <span v-else class="text-xs text-muted">—</span>
          </div>

          <div class="variable-enabled-column flex justify-center">
            <el-switch
              :model-value="row.enabled"
              size="small"
              :aria-label="`启用变量 ${row.key}`"
              @change="emit('status-change', row, $event)"
            />
          </div>

          <div class="variable-row-actions">
            <button
              type="button"
              class="variable-action-btn"
              :class="{ 'is-copied': isValueCopied(row.id) }"
              :aria-label="`复制变量值 ${row.key}`"
              :disabled="isValueLoading(row.id)"
              @click="emit('copy-value', row.id)"
            >
              <span
                :class="
                  isValueCopied(row.id) ? 'i-ep-check' : 'i-ep-copy-document'
                "
                aria-hidden="true"
              />
              <span>{{ isValueCopied(row.id) ? "已复制" : "复制" }}</span>
            </button>
            <button
              type="button"
              class="variable-action-btn"
              :aria-label="`编辑变量 ${row.key}`"
              @click="emit('edit', row)"
            >
              <span class="i-ep-edit-pen" aria-hidden="true" />
              <span>编辑</span>
            </button>
            <el-dropdown trigger="click" @command="handleCommand($event, row)">
              <button
                type="button"
                class="variable-more-btn"
                :aria-label="`更多操作 ${row.key}`"
              >
                <span class="i-ep-more-filled" />
              </button>
              <template #dropdown>
                <el-dropdown-menu class="modern-dropdown">
                  <el-dropdown-item command="toggle"
                    ><span
                      :class="row.enabled ? 'i-ep-close' : 'i-ep-check'"
                      class="mr-2"
                    />{{
                      row.enabled ? "停用变量" : "启用变量"
                    }}</el-dropdown-item
                  >
                  <el-dropdown-item command="delete" divided
                    ><span class="i-ep-delete mr-2 text-rose-500" /><span
                      class="text-rose-600 dark:text-rose-400"
                      >删除变量</span
                    ></el-dropdown-item
                  >
                </el-dropdown-menu>
              </template>
            </el-dropdown>
          </div>
        </div>

        <div
          v-if="isValueVisible(row.id) && needsExpandedPreview(row.value)"
          class="variable-expanded-value"
        >
          <pre class="custom-scrollbar"><code>{{ row.value }}</code></pre>
        </div>
      </div>

      <div v-if="variables.length && hasMore" class="py-3 text-center">
        <button
          type="button"
          class="collection-button"
          :disabled="loading"
          @click="emit('load-more')"
        >
          {{ loading ? "正在加载…" : "加载更多变量" }}
        </button>
      </div>
    </div>
  </section>
</template>

<script setup lang="ts">
import { computed } from "vue";
import type { VariablePageRow } from "../../composables/useVariablePageData";

const props = defineProps<{
  activeTab: string;
  searchQuery: string;
  variables: VariablePageRow[];
  tasks: { id: number; name: string }[];
  selectedIds: number[];
  isAllSelected: boolean;
  loading: boolean;
  hasMore: boolean;
  getTaskNames: (taskIds?: number[]) => string;
  isValueCopied: (id: number) => boolean;
  isValueLoading: (id: number) => boolean;
  isValueVisible: (id: number) => boolean;
}>();

const emit = defineEmits<{
  (e: "load-more"): void;
  (e: "select-all"): void;
  (e: "selection-change", row: VariablePageRow, selected: boolean): void;
  (e: "filter-task", taskId: number): void;
  (e: "toggle-value", id: number): void;
  (e: "copy-value", id: number): void;
  (e: "status-change", row: VariablePageRow, value: unknown): void;
  (e: "edit", row: VariablePageRow): void;
  (e: "delete", row: VariablePageRow): void;
}>();

const isGlobalScope = computed(() => props.activeTab === "Global");

const taskIdsFor = (row: VariablePageRow) =>
  row.task_ids?.length ? row.task_ids : row.scope_id ? [row.scope_id] : [];

const resolvedTaskTags = (row: VariablePageRow) =>
  taskIdsFor(row).map((id) => ({
    id,
    name: props.tasks.find((task) => task.id === id)?.name || `#${id}`,
  }));

const assignment = (row: VariablePageRow) =>
  row.scope === "Global" ? "所有任务" : props.getTaskNames(taskIdsFor(row));

const needsExpandedPreview = (value?: string) => {
  if (!value) return false;
  return value.includes("\n") || value.length > 56;
};

const expandedSummary = (value?: string) => {
  if (!value) return "（空）";
  const lines = value.split(/\r?\n/).length;
  return lines > 1 ? `${lines} 行内容` : `${value.length} 字符`;
};

const handleScroll = (event: Event) => {
  if (props.loading || !props.hasMore) return;
  const el = event.currentTarget as HTMLElement;
  if (el.scrollHeight - el.scrollTop - el.clientHeight <= 40) emit("load-more");
};

const handleCommand = (command: unknown, row: VariablePageRow) => {
  if (command === "edit") emit("edit", row);
  else if (command === "delete") emit("delete", row);
  else if (command === "toggle") emit("status-change", row, !row.enabled);
};
</script>

<style scoped>
.variable-table {
  container-type: inline-size;
}
.variable-detail-grid {
  display: grid;
  grid-template-columns: minmax(220px, 1.35fr) minmax(180px, 1fr) minmax(
      160px,
      0.9fr
    ) 56px 160px;
  gap: 16px;
  align-items: center;
  padding-inline: 14px;
}
.variable-table.is-global .variable-detail-grid {
  grid-template-columns: minmax(240px, 1.35fr) minmax(220px, 1.15fr) 56px 160px;
}
.variable-table-heading {
  min-height: 36px;
  flex-shrink: 0;
  border-bottom: 1px solid var(--border-light);
  background: var(--bg-subtle);
  color: var(--text-muted);
  font-size: 12px;
  font-weight: 500;
}
.variable-heading-identity,
.variable-identity-wrap {
  display: flex;
  align-items: center;
  gap: 8px;
  min-width: 0;
}
.variable-table-entry {
  border-bottom: 1px solid var(--border-light);
  transition: background-color 0.14s ease;
}
.variable-table-entry:hover {
  background: var(--bg-subtle);
}
.variable-table-entry.is-selected {
  background: var(--accent-subtle-bg);
}
.variable-table-entry.is-disabled .variable-identity,
.variable-table-entry.is-disabled .variable-value-cell,
.variable-table-entry.is-disabled .variable-task-chips {
  opacity: 0.48;
}
.variable-table-row {
  min-height: 56px;
}
.variable-check-btn {
  display: inline-flex;
  align-items: center;
  justify-content: center;
  width: 28px;
  height: 28px;
  flex-shrink: 0;
  border-radius: 6px;
  cursor: pointer;
}
.variable-check-btn:disabled {
  opacity: 0.35;
  cursor: not-allowed;
}
.variable-checkbox {
  display: inline-flex;
  align-items: center;
  justify-content: center;
  width: 15px;
  height: 15px;
  border: 1px solid var(--border-base);
  border-radius: 4px;
  background: var(--bg-card);
  color: var(--button-primary-text);
  transition:
    border-color 0.14s ease,
    background-color 0.14s ease,
    opacity 0.14s ease;
}
.variable-table-entry .variable-checkbox {
  opacity: 0.55;
}
.variable-table.has-selection .variable-table-entry .variable-checkbox,
.variable-table-entry:hover .variable-checkbox,
.variable-table-entry:focus-within .variable-checkbox,
.variable-checkbox.is-checked,
.variable-checkbox.is-indeterminate {
  opacity: 1;
}
.variable-check-btn:hover:not(:disabled) .variable-checkbox {
  border-color: var(--brand-primary);
}
.variable-checkbox.is-checked,
.variable-checkbox.is-indeterminate {
  border-color: var(--button-primary-bg);
  background: var(--button-primary-bg);
}
.variable-identity {
  display: flex;
  align-items: center;
  gap: 11px;
  flex: 1;
  min-width: 0;
  padding-block: 7px;
  border: 0;
  background: transparent;
  text-align: left;
  cursor: pointer;
}
.variable-key-icon {
  display: grid;
  place-items: center;
  width: 32px;
  height: 32px;
  flex-shrink: 0;
  border: 1px solid var(--border-light);
  border-radius: 7px;
  background: var(--bg-subtle);
  color: var(--text-secondary);
  font-size: 14px;
  transition:
    background-color 0.14s ease,
    color 0.14s ease,
    border-color 0.14s ease;
}
.variable-table-entry:hover .variable-key-icon {
  background: var(--bg-card);
  color: var(--text-default);
}
.variable-identity-text {
  display: flex;
  flex-direction: column;
  gap: 2px;
  min-width: 0;
}
.variable-identity strong {
  max-width: 100%;
  overflow: hidden;
  text-overflow: ellipsis;
  white-space: nowrap;
  color: var(--text-default);
  font-family: var(--font-mono);
  font-size: 13px;
  font-weight: 600;
}
.variable-identity:hover strong {
  color: var(--brand-primary);
}
.variable-remark,
.variable-inline-assignment {
  min-width: 0;
  overflow: hidden;
  text-overflow: ellipsis;
  white-space: nowrap;
  color: var(--text-muted);
  font-size: 12px;
}
.variable-value-cell {
  display: flex;
  align-items: center;
  min-width: 0;
}
.variable-value-trigger {
  display: inline-flex;
  align-items: center;
  gap: 7px;
  min-width: 0;
  max-width: 100%;
  height: 28px;
  padding: 0 9px;
  border: 1px solid transparent;
  border-radius: 6px;
  background: var(--bg-subtle);
  color: var(--text-muted);
  cursor: pointer;
  transition:
    background-color 0.14s ease,
    border-color 0.14s ease,
    color 0.14s ease;
}
.variable-table-entry:hover .variable-value-trigger,
.variable-value-trigger.is-revealed {
  background: var(--bg-card);
  border-color: var(--border-light);
}
.variable-value-trigger:hover:not(:disabled) {
  border-color: var(--border-base);
  color: var(--text-default);
}
.variable-value-trigger:disabled {
  opacity: 0.5;
  cursor: not-allowed;
}
.variable-value-eye {
  flex-shrink: 0;
  font-size: 13px;
  color: var(--text-muted);
}
.variable-value-trigger:hover .variable-value-eye,
.variable-value-trigger.is-revealed .variable-value-eye {
  color: var(--text-secondary);
}
.variable-value-mask {
  font-family: var(--font-mono);
  font-size: 12px;
  letter-spacing: 0.1em;
  user-select: none;
}
.variable-value-meta {
  color: var(--accent-subtle-text);
  font-size: 12px;
  font-weight: 500;
  font-variant-numeric: tabular-nums;
  white-space: nowrap;
}
.variable-value-inline {
  min-width: 0;
  overflow: hidden;
  text-overflow: ellipsis;
  white-space: nowrap;
  color: var(--text-default);
  font-family: var(--font-mono);
  font-size: 12px;
}
.variable-row-actions {
  display: flex;
  align-items: center;
  justify-content: flex-end;
  gap: 2px;
  white-space: nowrap;
}
.variable-action-btn,
.variable-more-btn {
  display: inline-flex;
  align-items: center;
  justify-content: center;
  gap: 4px;
  min-height: 30px;
  border: 1px solid transparent;
  border-radius: 6px;
  color: var(--text-muted);
  font-size: 12px;
  font-weight: 500;
  transition:
    background-color 0.14s ease,
    border-color 0.14s ease,
    color 0.14s ease;
}
.variable-action-btn {
  padding: 0 7px;
}
.variable-more-btn {
  width: 30px;
}
.variable-table-entry:hover .variable-action-btn,
.variable-table-entry:hover .variable-more-btn {
  color: var(--text-secondary);
}
.variable-action-btn:hover:not(:disabled),
.variable-more-btn:hover {
  border-color: var(--border-light);
  background: var(--bg-card);
  color: var(--text-default);
}
.variable-action-btn.is-copied {
  color: var(--success-subtle-text) !important;
}
.variable-action-btn:disabled {
  opacity: 0.45;
  cursor: not-allowed;
}
.variable-expanded-value {
  padding: 0 16px 12px 92px;
}
.variable-expanded-value pre {
  margin: 0;
  max-width: 720px;
  max-height: 180px;
  overflow: auto;
  padding: 10px 12px;
  border: 1px solid var(--border-light);
  border-radius: 8px;
  background: var(--bg-subtle);
  color: var(--text-default);
  font-family: var(--font-mono);
  font-size: 12px;
  line-height: 1.6;
  white-space: pre-wrap;
  word-break: break-all;
}
.variable-task-chips {
  display: flex;
  align-items: center;
  gap: 5px;
  min-width: 0;
  overflow: hidden;
}
.variable-task-chip {
  max-width: 120px;
  overflow: hidden;
  text-overflow: ellipsis;
  white-space: nowrap;
  padding: 2px 8px;
  border-radius: 5px;
  background: var(--bg-subtle);
  color: var(--text-secondary);
  font-size: 11.5px;
  font-weight: 500;
  transition:
    background-color 0.14s ease,
    color 0.14s ease;
}
.variable-table-entry:hover .variable-task-chip {
  background: var(--bg-card);
  box-shadow: inset 0 0 0 1px var(--border-light);
}
.variable-task-chip:hover {
  background: var(--accent-subtle-bg) !important;
  color: var(--accent-subtle-text);
  box-shadow: inset 0 0 0 1px var(--accent-subtle-border) !important;
}
.variable-task-more {
  flex-shrink: 0;
  padding: 2px 5px;
  color: var(--text-muted);
  font-size: 11.5px;
  font-variant-numeric: tabular-nums;
}
.variable-inline-assignment {
  display: none;
}
@container (max-width: 1000px) {
  .variable-detail-grid {
    grid-template-columns: minmax(190px, 1.3fr) minmax(160px, 1fr) 56px 150px;
    gap: 12px;
  }
  .variable-assignment-column {
    display: none;
  }
  .variable-inline-assignment {
    display: block;
  }
}
@container (max-width: 700px) {
  .variable-detail-grid,
  .variable-table.is-global .variable-detail-grid {
    grid-template-columns: minmax(160px, 1fr) minmax(130px, 0.9fr) 108px;
    gap: 8px;
    padding-inline: 12px;
  }
  .variable-enabled-column,
  .variable-action-btn > span:last-child {
    display: none;
  }
  .variable-action-btn {
    width: 30px;
    padding: 0;
  }
  .variable-expanded-value {
    padding-inline: 12px;
  }
}
@container (max-width: 480px) {
  .variable-detail-grid,
  .variable-table.is-global .variable-detail-grid {
    grid-template-columns: minmax(0, 1fr) 108px;
  }
  .variable-value-cell {
    grid-column: 1 / -1;
    grid-row: 2;
    padding: 0 0 8px 36px;
  }
  .variable-table-heading > :nth-child(2) {
    display: none;
  }
  .variable-table-row > :last-child {
    grid-column: 2;
    grid-row: 1;
  }
}
</style>
