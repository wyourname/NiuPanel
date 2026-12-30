<template>
  <div class="runtime-setup">
    <p class="text-sm">
      尚未安装 {{ envType === "node" ? "Node.js" : "Python" }} 环境
    </p>
    <div class="mt-3 flex items-center gap-2">
      <el-input
        v-model.trim="version"
        :disabled="installing"
        :placeholder="
          envType === 'node' ? '版本号，如 24.15.0' : '版本号，如 3.13'
        "
        aria-label="安装环境版本"
      />
      <el-button
        type="primary"
        :loading="installing"
        :disabled="!version"
        @click="install"
        >安装</el-button
      >
    </div>
    <p v-if="message" class="mt-2 text-xs leading-5" role="status">
      {{ message }}
    </p>
  </div>
</template>
<script setup lang="ts">
import { ref, watch } from "vue";
import { useTimeoutPoll } from "@vueuse/core";
import { createEnvironment } from "@/api/environment";
import { getJob } from "@/api/jobs";

const props = defineProps<{ envType: string }>();
const emit = defineEmits<{
  (event: "installed", version: string): void;
  (event: "busy", value: boolean): void;
}>();
const version = ref("");
const installing = ref(false);
watch(installing, (value) => emit("busy", value), { immediate: true });
const message = ref("");
const jobId = ref(0);
const { resume, pause } = useTimeoutPoll(
  async () => {
    try {
      const { data } = await getJob(jobId.value);
      if (data.status === "Finished") {
        pause();
        installing.value = false;
        message.value = "安装完成";
        emit("installed", version.value);
      } else if (["Failed", "Cancelled"].includes(data.status)) {
        pause();
        installing.value = false;
        message.value =
          data.status === "Failed"
            ? `安装失败（作业 #${jobId.value}），请检查运行环境后重试`
            : "安装已取消";
      } else message.value = "正在安装，可继续填写变量";
    } catch {
      message.value = "暂时无法读取安装状态，正在重试";
    }
  },
  1500,
  { immediate: false },
);
const install = async () => {
  installing.value = true;
  message.value = "正在提交安装";
  try {
    const { data } = await createEnvironment(
      { version: version.value },
      props.envType === "node" ? "node" : "python",
    );
    jobId.value = data;
    resume();
  } catch {
    installing.value = false;
    message.value = "安装提交失败，请重试";
  }
};
</script>
<style scoped>
.runtime-setup {
  padding: 14px 0;
  border-top: 1px solid var(--border-light);
  color: var(--text-secondary);
}
</style>
