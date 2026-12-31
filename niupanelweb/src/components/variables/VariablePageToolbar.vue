<template>
  <header
    class="collection-toolbar collection-toolbar--unified"
    aria-label="变量工具栏"
  >
    <div class="collection-filter-bar" aria-label="变量筛选">
      <div class="segmented-tabs" role="group" aria-label="变量作用域">
        <button
          v-for="tab in scopeTabs"
          :key="tab.value"
          type="button"
          class="segmented-tabs__item"
          :class="{ 'is-active': activeTab === tab.value }"
          :aria-pressed="activeTab === tab.value"
          @click="emit('select-scope', tab.value)"
        >
          {{ tab.label }}
        </button>
      </div>
      <el-select
        v-if="activeTab === 'Script'"
        :model-value="scopedTaskId"
        aria-label="筛选关联任务"
        placeholder="全部关联任务"
        clearable
        filterable
        @update:model-value="emit('select-task', $event)"
      >
        <el-option
          v-for="task in tasks"
          :key="task.id"
          :value="task.id"
          :label="task.name"
        />
      </el-select>
      <span
        v-if="loading"
        class="i-ep-loading animate-spin text-primary"
        role="status"
        aria-label="正在加载变量"
      />
    </div>
    <label class="collection-search">
      <span class="i-ep-search" aria-hidden="true" />
      <input
        :value="searchQuery"
        type="search"
        inputmode="search"
        autocomplete="off"
        aria-label="搜索变量名或备注"
        placeholder="搜索变量名或备注"
        @input="emit('search-input', ($event.target as HTMLInputElement).value)"
      />
    </label>
    <div class="collection-actions">
      <el-dropdown trigger="click" @command="handleActionCommand">
        <button
          type="button"
          class="collection-icon-button"
          aria-label="更多变量操作"
          title="导入或导出变量"
        >
          <span class="i-ep-more-filled" />
        </button>
        <template #dropdown
          ><el-dropdown-menu class="modern-dropdown">
            <el-dropdown-item command="import"
              ><span class="i-ep-upload mr-2" />导入 JSON</el-dropdown-item
            >
            <el-dropdown-item command="export"
              ><span class="i-ep-download mr-2" />导出变量</el-dropdown-item
            >
          </el-dropdown-menu></template
        >
      </el-dropdown>
      <button
        type="button"
        class="collection-button is-primary"
        @click="emit('create')"
      >
        <span class="i-ep-plus" />新建变量
      </button>
    </div>
  </header>
</template>
<script setup lang="ts">
defineProps<{
  activeTab: string;
  searchQuery: string;
  loading: boolean;
  scopedTaskId: number | null;
  tasks: { id: number; name: string }[];
}>();
const emit = defineEmits<{
  (event: "create"): void;
  (event: "import"): void;
  (event: "export"): void;
  (event: "search-input", query: string): void;
  (event: "select-scope", scope: "Global" | "Script"): void;
  (event: "select-task", taskId?: number | null): void;
}>();
const scopeTabs = [
  { label: "全局变量", value: "Global" as const },
  { label: "任务变量", value: "Script" as const },
];
const handleActionCommand = (command: unknown) => {
  if (command === "import") emit("import");
  else if (command === "export") emit("export");
};
</script>
