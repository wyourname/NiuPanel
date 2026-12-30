<template>
  <section class="min-w-0 rounded-lg border border-light bg-card p-4">
    <h2 class="text-sm font-semibold">24 小时执行趋势</h2>
    <div ref="trendChartRef" class="h-[280px] w-full"></div>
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
