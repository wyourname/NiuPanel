<template>
  <div
    class="flex flex-col overflow-hidden rounded-md border border-light bg-card md:min-h-[320px]"
  >
    <div
      class="flex min-h-10 items-center justify-between border-b border-light/70 px-4 py-2"
    >
      <div class="flex items-center gap-2">
        <div class="i-ep-monitor text-sm text-primary"></div>
        <span class="text-[13px] font-bold text-default">节点状态</span>
      </div>
    </div>
    <div class="flex flex-1 flex-col p-4 md:p-5">
      <el-skeleton :loading="loading" animated :count="3">
        <template #default>
          <div class="flex flex-col gap-3.5 md:gap-4">
            <div class="flex items-center gap-3">
              <div
                class="flex-center h-8 w-8 shrink-0 rounded-md border border-light/50 bg-base"
              >
                <div class="i-ep-platform text-sm opacity-50"></div>
              </div>
              <div class="flex min-w-0 flex-col">
                <span class="text-[11px] font-medium text-muted">操作系统</span>
                <span class="truncate text-xs font-medium text-default">
                  {{ sysInfo.os_info }}
                </span>
              </div>
            </div>

            <div class="flex items-center gap-3">
              <div
                class="flex-center h-8 w-8 shrink-0 rounded-md border border-light/50 bg-base"
              >
                <div class="i-ep-connection text-sm opacity-50"></div>
              </div>
              <div class="flex min-w-0 flex-col">
                <span class="text-[11px] font-medium text-muted">节点地址</span>
                <span class="font-mono text-xs font-medium text-default">
                  {{ sysInfo.public_ip || "本地节点" }}
                </span>
              </div>
            </div>

            <div class="flex items-center gap-3">
              <div
                class="flex-center h-8 w-8 shrink-0 rounded-md border border-light/50 bg-base"
              >
                <div class="i-ep-sort text-sm opacity-50"></div>
              </div>
              <div class="flex min-w-0 flex-col">
                <span class="text-[11px] font-medium text-muted">网络速率</span>
                <NetworkRateDisplay
                  :upload="sysInfo.network_upload_speed"
                  :download="sysInfo.network_download_speed"
                />
              </div>
            </div>

            <div class="flex flex-col gap-1.5">
              <div class="flex items-center justify-between">
                <span class="text-[11px] font-medium text-muted">磁盘</span>
                <span class="font-mono text-[11px] text-muted">
                  {{ diskPercentage }}%
                </span>
              </div>
              <div class="h-1.5 w-full overflow-hidden rounded-full bg-base">
                <div
                  class="h-full rounded-full transition-all duration-1000 ease-out"
                  :class="diskBarClass"
                  :style="{ width: diskPercentage + '%' }"
                ></div>
              </div>
            </div>
          </div>

          <div class="mt-4 flex gap-2 border-t border-light/70 pt-4">
            <el-button
              type="primary"
              class="!h-10 md:!h-9 flex-1 !rounded-md !text-xs font-semibold"
              @click="emit('open-tasks')"
            >
              <div class="i-ep-plus mr-1"></div>
              任务管理
            </el-button>
            <el-button
              class="!h-10 md:!h-9 flex-1 !rounded-md !border-light !text-xs font-semibold"
              @click="emit('open-share')"
            >
              <div class="i-ep-download mr-1"></div>
              资源中心
            </el-button>
          </div>
        </template>
      </el-skeleton>
    </div>
  </div>
</template>

<script setup lang="ts">
import { computed } from "vue";
import type { OverviewSystemInfo } from "@/types";
import NetworkRateDisplay from "@/components/common/NetworkRateDisplay.vue";

const props = defineProps<{
  diskPercentage: number;
  loading: boolean;
  sysInfo: OverviewSystemInfo;
}>();

const emit = defineEmits<{
  (event: "open-share"): void;
  (event: "open-tasks"): void;
}>();

const diskBarClass = computed(() => {
  if (props.diskPercentage > 90) return "bg-rose-500";
  if (props.diskPercentage > 70) return "bg-amber-500";
  return "bg-primary";
});
</script>
