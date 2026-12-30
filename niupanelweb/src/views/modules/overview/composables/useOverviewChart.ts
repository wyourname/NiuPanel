import { useResizeObserver } from "@vueuse/core";
import { onScopeDispose, ref, type Ref } from "vue";
import * as echarts from "echarts/core";
import { BarChart } from "echarts/charts";
import { GridComponent, TooltipComponent } from "echarts/components";
import { CanvasRenderer } from "echarts/renderers";
echarts.use([BarChart, GridComponent, TooltipComponent, CanvasRenderer]);
import { useAppStore } from "@/stores/app";
import type { OverviewChartData } from "@/types";

export function useOverviewChart(chartData: Ref<OverviewChartData>) {
  const appStore = useAppStore();
  const trendChartRef = ref<HTMLElement | null>(null);
  let trendChart: echarts.ECharts | null = null;
  const initCharts = () => {
    if (!trendChartRef.value) return;

    const dom = trendChartRef.value;

    if (!dom.clientWidth || !dom.clientHeight) return;

    if (!trendChart) {
      trendChart = echarts.init(dom);
    }
  };

  const updateCharts = () => {
    if (!trendChart) return;

    const isMobile = appStore.isMobile;
    const styles = getComputedStyle(document.documentElement);
    const textColor = styles.getPropertyValue("--text-secondary").trim();
    const gridColor = styles.getPropertyValue("--border-light").trim();

    trendChart.setOption({
      tooltip: {
        trigger: "axis",
        axisPointer: { type: "shadow" },
        backgroundColor: styles.getPropertyValue("--bg-card").trim(),
        borderColor: gridColor,
        textStyle: { color: textColor, fontSize: 12 },
      },
      grid: {
        left: "0%",
        right: "0%",
        bottom: "5%",
        top: "10%",
        containLabel: true,
      },
      xAxis: {
        type: "category",
        data: chartData.value.hours,
        axisLabel: {
          interval: isMobile ? 5 : 2,
          color: textColor,
          fontSize: 12,
        },
        axisLine: { show: false },
        axisTick: { show: false },
      },
      yAxis: {
        type: "value",
        splitLine: { lineStyle: { color: gridColor, type: "dashed" } },
        axisLabel: { color: textColor, fontSize: 12 },
      },
      series: [
        {
          name: "成功",
          type: "bar",
          stack: "total",
          itemStyle: { color: "#10b981", borderRadius: [0, 0, 0, 0] },
          barWidth: "40%",
          data: chartData.value.success,
        },
        {
          name: "失败",
          type: "bar",
          stack: "total",
          itemStyle: { color: "#ef4444" },
          data: chartData.value.failed,
        },
      ],
    });
  };

  useResizeObserver(trendChartRef, () => {
    if (!trendChartRef.value?.clientWidth) return;
    initCharts();
    trendChart?.resize();
    updateCharts();
  });

  onScopeDispose(() => {
    trendChart?.dispose();
    trendChart = null;
  });

  return {
    initCharts,
    trendChartRef,
    updateCharts,
  };
}
