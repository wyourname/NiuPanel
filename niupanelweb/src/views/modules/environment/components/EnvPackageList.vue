<template>
  <div class="dependency-package-list custom-scrollbar" :aria-busy="loading">
    <div v-if="loading" aria-label="正在加载依赖列表" class="px-4 py-1">
      <el-skeleton v-for="item in 6" :key="item" animated :loading="true">
        <template #template>
          <div class="flex items-center gap-3 border-b border-light py-3">
            <el-skeleton-item variant="text" style="width: 42%" />
            <el-skeleton-item
              variant="text"
              style="width: 18%; margin-left: auto"
            />
            <el-skeleton-item
              variant="button"
              style="width: 52px; height: 26px"
            />
          </div>
        </template>
      </el-skeleton>
    </div>

    <div
      v-else-if="packages.length === 0"
      class="dependency-package-empty text-center flex-col-center"
    >
      <span
        :class="filtered ? 'i-ep-search' : 'i-ep-box'"
        class="mb-2.5 text-2xl text-muted"
        aria-hidden="true"
      ></span>
      <div class="text-sm font-medium text-secondary">
        {{ filtered ? "没有匹配的依赖" : "暂未安装依赖" }}
      </div>
      <button
        v-if="filtered"
        type="button"
        class="mt-2.5 min-h-8 rounded-md px-3 text-xs font-medium text-primary hover:bg-soft"
        @click="emit('clear-filter')"
      >
        清除筛选
      </button>
    </div>

    <table v-else class="dependency-package-table" aria-label="已安装的依赖包">
      <colgroup>
        <col />
        <col class="dependency-package-version" />
        <col class="dependency-package-action" />
      </colgroup>
      <thead>
        <tr>
          <th scope="col">依赖包</th>
          <th scope="col" class="dependency-package-version">版本</th>
          <th scope="col" class="dependency-package-action">操作</th>
        </tr>
      </thead>
      <tbody>
        <tr
          v-for="row in packages"
          :key="row.name"
          class="dependency-package-row"
        >
          <td>
            <span
              class="break-all font-mono text-[13px] font-medium text-default"
            >
              {{ row.name }}
            </span>
            <span
              class="mt-0.5 block break-all font-mono text-xs text-muted md:hidden"
            >
              {{ row.version }}
            </span>
          </td>
          <td class="dependency-package-version">
            <span
              class="inline-flex max-w-full truncate rounded bg-subtle px-2 py-0.5 font-mono text-xs tabular-nums text-secondary"
              :title="row.version"
            >
              {{ row.version }}
            </span>
          </td>
          <td class="dependency-package-action">
            <button
              type="button"
              class="dependency-package-uninstall"
              :disabled="busy || Boolean(uninstallingPackage)"
              :title="`卸载 ${row.name}`"
              :aria-label="`卸载 ${row.name}`"
              @click="emit('uninstall', row.name)"
            >
              <span
                :class="
                  uninstallingPackage === row.name
                    ? 'i-ep-loading animate-spin motion-reduce:animate-none'
                    : 'i-ep-delete'
                "
                aria-hidden="true"
              ></span>
              <span>{{
                uninstallingPackage === row.name ? "处理中" : "卸载"
              }}</span>
            </button>
          </td>
        </tr>
      </tbody>
    </table>
  </div>
</template>

<script setup lang="ts">
import type { Package } from "@/types";

withDefaults(
  defineProps<{
    busy: boolean;
    loading: boolean;
    packages: Package[];
    filtered?: boolean;
    uninstallingPackage: string;
  }>(),
  {
    filtered: false,
  },
);

const emit = defineEmits<{
  (event: "install"): void;
  (event: "clear-filter"): void;
  (event: "uninstall", packageName: string): void;
}>();
</script>

<style scoped>
.dependency-package-list {
  min-width: 0;
  flex: 1 0 auto;
}

.dependency-package-table {
  width: 100%;
  table-layout: fixed;
  border-spacing: 0;
  text-align: left;
  font-size: 13px;
  line-height: 20px;
}

.dependency-package-table th {
  padding: 8px 16px;
  border-bottom: 1px solid var(--border-light);
  background: var(--bg-subtle);
  color: var(--text-muted);
  font-size: 12px;
  font-weight: 500;
}

.dependency-package-table td {
  height: 44px;
  padding: 6px 16px;
  border-bottom: 1px solid var(--border-light);
}

.dependency-package-table .dependency-package-version {
  display: none;
  width: 30%;
}

.dependency-package-table .dependency-package-action {
  width: 88px;
  padding-right: 12px;
  padding-left: 8px;
  text-align: right;
}

.dependency-package-row {
  transition: background-color 0.14s ease;
}

.dependency-package-row:hover {
  background: var(--bg-subtle);
}

.dependency-package-row:last-child td {
  border-bottom: 0;
}

.dependency-package-empty {
  min-height: 220px;
  padding: 24px 20px;
}

.dependency-package-uninstall {
  display: inline-flex;
  align-items: center;
  justify-content: center;
  gap: 5px;
  min-height: 30px;
  padding: 0 9px;
  border: 1px solid transparent;
  border-radius: 6px;
  color: var(--text-muted);
  font-size: 12px;
  font-weight: 500;
  cursor: pointer;
  transition:
    background-color 0.14s ease,
    color 0.14s ease;
}

.dependency-package-row:hover .dependency-package-uninstall {
  color: var(--text-secondary);
}

.dependency-package-uninstall:hover:not(:disabled) {
  background: var(--danger-subtle-bg);
  color: var(--danger-subtle-text);
}

.dependency-package-uninstall:disabled {
  cursor: not-allowed;
  opacity: 0.45;
}

.dependency-package-uninstall:focus-visible {
  outline: 2px solid var(--el-color-primary);
  outline-offset: 2px;
}

@media (max-width: 768px) {
  .dependency-package-table td {
    height: 52px;
  }

  .dependency-package-uninstall {
    min-height: 44px;
    padding: 0 10px;
    color: var(--text-secondary);
  }
}

@media (min-width: 769px) {
  .dependency-package-list {
    min-height: 0;
    flex: 1 1 auto;
    overflow-y: auto;
  }

  .dependency-package-table th {
    position: sticky;
    z-index: 1;
    top: 0;
  }

  .dependency-package-table col.dependency-package-version {
    display: table-column;
  }

  .dependency-package-table th.dependency-package-version,
  .dependency-package-table td.dependency-package-version {
    display: table-cell;
  }
}
</style>
