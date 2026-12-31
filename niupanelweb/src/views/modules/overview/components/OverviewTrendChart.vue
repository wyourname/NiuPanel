<template>
  <section class="min-w-0 overflow-hidden rounded-md border border-light bg-card">
    <div
      class="flex min-h-10 items-center gap-2 border-b border-light/70 px-4 py-2"
    >
      <div class="i-ep-data-line text-sm text-primary" aria-hidden="true"></div>
      <h2 class="m-0 text-[13px] font-bold text-default">24 小时执行趋势</h2>
    </div>
    <div class="p-3 md:p-4">
      <div ref="trendChartRef" class="h-[210px] w-full md:h-[260px]"></div>
    </div>
  </section>
</template>
<script setup lang="ts">
import { onMounted, toRef, watch } from "vue";
import type { OverviewChartData } from "@/types";
import { useAppStore } from "@/stores/app";
import { useOverviewChart } from "../composables/useOverviewChart";
const props = defineProps<{ data: OverviewChartData }>();
const app = useAppStore();
const { trendChartRef, initCharts, updateCharts } = useOverviewChart(
  toRef(props, "data"),
);
onMounted(() => {
  initCharts();
  updateCharts();
});
watch([() => props.data, () => app.isDark], () => updateCharts());
</script>
