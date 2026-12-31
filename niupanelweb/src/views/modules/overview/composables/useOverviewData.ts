import {
  computed,
  onActivated,
  onDeactivated,
  onMounted,
  onScopeDispose,
  ref,
} from "vue";
import { getTasks } from "@/api/tasks";
import type { Task } from "@/types";
import { getSystemOverview } from "@/api/overview";
import { useSystemMetrics } from "@/composables/useSystemMetrics";
import type {
  OverviewActivityItem,
  OverviewChartData,
  OverviewSystemInfo,
  OverviewTaskStats,
} from "@/types";

export function useOverviewData() {
  const loading = ref(true);
  const loadError = ref(false);
  const runningTasks = ref<Task[]>([]);
  const failedTasks = ref<Task[]>([]);
  const stats = ref<OverviewTaskStats>({
    total: 0,
    running: 0,
    failed_today: 0,
    next_run: null,
  });
  const { metrics } = useSystemMetrics();
  const overviewInfo = ref<OverviewSystemInfo>({
    cpu_usage: 0,
    memory_total: 0,
    memory_used: 0,
    disk_total: 0,
    disk_used: 0,
    uptime: 0,
    os_info: "-",
    public_ip: null,
  });
  const sysInfo = computed<OverviewSystemInfo>(() => ({
    ...overviewInfo.value,
    ...(metrics.value ?? {}),
    cpu_usage: Number(
      (metrics.value?.cpu_usage ?? overviewInfo.value.cpu_usage).toFixed(1),
    ),
    network_upload_speed: metrics.value?.network_upload_speed ?? null,
    network_download_speed: metrics.value?.network_download_speed ?? null,
  }));
  const recentActivity = ref<OverviewActivityItem[]>([]);
  const chartData = ref<OverviewChartData>({
    hours: [],
    success: [],
    failed: [],
  });

  let pollTimer: ReturnType<typeof setInterval> | null = null;
  const nextRunTime = computed(() => {
    if (stats.value.next_run === null) return "暂无计划";

    const diff = stats.value.next_run - Date.now() / 1000;
    if (diff < 0) return "即将执行";
    if (diff < 60) return `${Math.max(0, Math.floor(diff))} 秒后`;
    return new Date(stats.value.next_run * 1000).toLocaleTimeString([], {
      hour: "2-digit",
      minute: "2-digit",
      hour12: false,
    });
  });

  const diskPercentage = computed(() =>
    sysInfo.value.disk_total === 0
      ? 0
      : Math.round((sysInfo.value.disk_used / sysInfo.value.disk_total) * 100),
  );

  const loadData = async (isPolling = false) => {
    if (!isPolling) loading.value = true;
    try {
      const [res, running, failed] = await Promise.all([
        getSystemOverview(),
        getTasks(1, 5, undefined, "Running"),
        getTasks(1, 5, undefined, "Failed"),
      ]);
      runningTasks.value = running.data.items;
      failedTasks.value = failed.data.items;
      const data = res.data;
      stats.value = data.task_stats;
      overviewInfo.value = {
        cpu_usage: parseFloat(data.cpu_usage.toFixed(1)),
        memory_total: data.memory_total,
        memory_used: data.memory_used,
        disk_total: data.disk_total,
        disk_used: data.disk_used,
        uptime: data.uptime,
        os_info: data.os_info,
        public_ip: data.public_ip,
      };
      recentActivity.value = data.recent_activity;
      chartData.value = data.chart_data;
      loadError.value = false;
    } catch {
      loadError.value = true;
    } finally {
      if (!isPolling) {
        loading.value = false;
      }
    }
  };

  const startPolling = () => {
    if (pollTimer) return;
    void loadData();
    pollTimer = setInterval(() => {
      void loadData(true);
    }, 10000);
  };
  const stopPolling = () => {
    if (pollTimer) clearInterval(pollTimer);
    pollTimer = null;
  };
  onMounted(startPolling);
  onActivated(startPolling);
  onDeactivated(stopPolling);

  onScopeDispose(stopPolling);

  return {
    chartData,
    runningTasks,
    failedTasks,
    diskPercentage,
    loadData,
    loading,
    loadError,
    nextRunTime,
    recentActivity,
    stats,
    sysInfo,
  };
}
