<template>
  <header
    class="collection-toolbar environment-toolbar"
    aria-label="环境工具栏"
  >
    <div
      class="environment-type-filter segmented-tabs"
      role="group"
      aria-label="环境类型"
    >
      <button
        v-for="item in filterItems"
        :key="item.value"
        type="button"
        class="segmented-tabs__item"
        :class="{ 'is-active': filterType === item.value }"
        :aria-pressed="filterType === item.value"
        @click="filterValue = item.value"
      >
        {{ item.label }}
      </button>
    </div>
    <div class="collection-actions">
      <button
        type="button"
        class="collection-icon-button"
        title="运行记录"
        aria-label="运行记录"
        @click="emit('open-jobs')"
      >
        <span class="i-ep-list" />
      </button>
      <button
        type="button"
        class="collection-icon-button"
        :title="filterType === 'sh' ? 'Linux 软件源说明' : '修改依赖源'"
        aria-label="修改依赖源"
        @click="emit('open-mirror')"
      >
        <span class="i-ep-setting" />
      </button>
      <button
        v-if="filterType !== 'sh'"
        type="button"
        class="collection-button is-primary"
        @click="emit('create')"
      >
        <span class="i-ep-plus" />{{ createButtonText }}
      </button>
      <span
        v-if="loading"
        class="i-ep-loading animate-spin text-primary"
        role="status"
        aria-label="读取环境中"
      />
    </div>
  </header>
</template>
<script setup lang="ts">
import { computed } from "vue";
import type { EnvType } from "@/types";

const filterItems: Array<{ label: string; value: EnvType }> = [
  { label: "Python", value: "python" },
  { label: "Node.js", value: "node" },
  { label: "Linux", value: "sh" },
];

const props = defineProps<{
  filterType: EnvType;
  isMobile: boolean;
  loading: boolean;
}>();

const emit = defineEmits<{
  (event: "create"): void;
  (event: "open-jobs"): void;
  (event: "open-mirror"): void;
  (event: "update:filterType", value: EnvType): void;
}>();

const filterValue = computed({
  get: () => props.filterType,
  set: (value) => emit("update:filterType", value),
});

const createButtonText = computed(() => {
  if (props.filterType === "node") {
    return props.isMobile ? "安装" : "安装版本";
  }
  return props.isMobile ? "添加" : "添加环境";
});
</script>

<style scoped>
.environment-toolbar {
  flex-wrap: wrap;
}
.environment-type-filter {
  padding: 3px;
}
@media (max-width: 768px) {
  .environment-type-filter {
    flex: 1 0 100%;
  }
  .environment-type-filter button {
    flex: 1;
    min-height: 44px;
  }
  .environment-toolbar .collection-actions {
    width: 100%;
  }
  .environment-toolbar .is-primary {
    margin-left: auto;
  }
}
</style>
