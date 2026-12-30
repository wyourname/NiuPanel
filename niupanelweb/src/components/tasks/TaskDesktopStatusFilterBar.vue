<template>
  <div
    class="task-status-filters segmented-tabs shrink-0"
    role="group"
    aria-label="按任务状态筛选"
  >
    <button
      v-for="item in statusPills"
      :key="item.value"
      type="button"
      :aria-pressed="statusValue === item.value"
      :title="item.label"
      :aria-label="item.label"
      class="task-status-filter segmented-tabs__item focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-primary/40"
      :class="{ 'is-active': statusValue === item.value }"
      @click="statusValue = item.value"
    >
      {{ item.label }}
    </button>
  </div>
</template>

<script setup lang="ts">
import { computed } from "vue";
import { statusPills } from "../../composables/useTaskPresentation";

const props = defineProps<{
  statusFilter: string;
}>();

const emit = defineEmits<{
  (event: "update:statusFilter", value: string): void;
}>();

const statusValue = computed({
  get: () => props.statusFilter,
  set: (value: string) => emit("update:statusFilter", value),
});
</script>

<style scoped>
.task-status-filters {
  flex-wrap: nowrap;
}
.task-status-filter {
  min-width: 0;
  white-space: nowrap;
  cursor: pointer;
}
@container (max-width: 680px) {
  .task-status-filters {
    display: flex;
    width: 100%;
  }
  .task-status-filter {
    flex: 1;
  }
}
</style>
