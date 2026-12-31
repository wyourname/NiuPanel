<template>
  <div v-if="views.length || filtered" class="saved-task-views">
    <el-select
      v-if="views.length"
      :model-value="activeView?.name || ''"
      placeholder="保存的视图"
      size="small"
      aria-label="保存的任务视图"
      clearable
      @change="applyView"
    >
      <el-option
        v-for="view in views"
        :key="view.name"
        :label="view.name"
        :value="view.name"
      />
    </el-select>
    <button
      v-if="activeView"
      type="button"
      class="saved-view-action"
      aria-label="删除当前视图"
      @click="views = views.filter((view) => view.name !== activeView?.name)"
    >
      <span class="i-ep-delete"></span>
    </button>
    <button
      v-else-if="filtered && !naming"
      type="button"
      class="saved-view-action"
      @click="naming = true"
    >
      保存筛选
    </button>
    <form
      v-if="naming"
      class="flex min-w-0 flex-1 gap-1"
      @submit.prevent="save"
    >
      <input
        v-model.trim="name"
        aria-label="视图名称"
        placeholder="视图名称"
        maxlength="32"
        class="min-w-0 flex-1 rounded border border-light bg-card px-2 text-xs"
        required
      />
      <button type="submit" class="saved-view-action">保存</button
      ><button
        type="button"
        class="saved-view-action"
        aria-label="取消保存视图"
        @click="naming = false"
      >
        <span class="i-ep-close"></span>
      </button>
    </form>
  </div>
</template>
<script setup lang="ts">
import { computed, ref } from "vue";
import { useStorage } from "@vueuse/core";
import { storageKey } from "@/utils/storage";
const query = defineModel<string>("query", { required: true });
const status = defineModel<string>("status", { required: true });
const views = useStorage<{ name: string; query: string; status: string }[]>(
  storageKey("task_views"),
  [],
);
const naming = ref(false);
const name = ref("");
const filtered = computed(() => !!query.value || status.value !== "all");
const activeView = computed(() =>
  views.value.find(
    (view) => view.query === query.value && view.status === status.value,
  ),
);
const applyView = (name: string) => {
  const view = views.value.find((item) => item.name === name);
  query.value = view?.query || "";
  status.value = view?.status || "all";
};
const save = () => {
  if (!name.value) return;
  views.value = [
    ...views.value.filter((view) => view.name !== name.value),
    { name: name.value, query: query.value, status: status.value },
  ];
  naming.value = false;
  name.value = "";
};
</script>
<style scoped>
.saved-task-views {
  display: flex;
  align-items: center;
  min-height: 44px;
  gap: 4px;
  padding: 4px 12px;
  border-bottom: 1px solid var(--border-light);
}
.saved-view-action {
  min-height: 32px;
  padding: 4px 8px;
  font-size: 12px;
  color: var(--brand-primary);
  border-radius: 5px;
  white-space: nowrap;
}
.saved-view-action:hover {
  background: var(--bg-soft);
}
@media (max-width: 768px) {
  .saved-view-action {
    min-height: 44px;
  }
  .saved-task-views :deep(.el-select__wrapper) {
    min-height: 44px;
  }
}
</style>
