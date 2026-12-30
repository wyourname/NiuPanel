<template>
  <main
    class="app-viewport flex items-center justify-center overflow-y-auto bg-base p-5"
  >
    <div class="w-full max-w-[440px]">
      <div class="navigation-mark mb-6">N</div>
      <h1 class="mb-2 text-2xl font-semibold text-default">从第一个任务开始</h1>
      <p class="mb-8 text-sm leading-6 text-secondary">
        导入脚本，按需设置定时和变量。
      </p>
      <div class="onboarding-actions">
        <button
          v-for="item in actions"
          :key="item.action"
          type="button"
          :disabled="loading"
          @click="start(item.action)"
        >
          <span :class="item.icon" class="text-xl text-primary"></span
          ><span class="flex-1">{{ item.label }}</span
          ><span class="i-ep-arrow-right text-muted"></span>
        </button>
      </div>
      <button
        type="button"
        class="mt-5 min-h-11 px-1 text-sm text-secondary hover:text-primary"
        :disabled="loading"
        @click="start('tasks')"
      >
        进入任务列表
      </button>
    </div>
  </main>
</template>
<script setup lang="ts">
import { nextTick, ref } from "vue";
import { useRouter } from "vue-router";
import request from "@/utils/request";
import { useWorkspaceStore } from "@/stores/workspace";
const router = useRouter();
const workspace = useWorkspaceStore();
const loading = ref(false);
const actions = [
  { action: "create", label: "上传或选择脚本", icon: "i-ep-upload" },
  { action: "import", label: "从 URL 导入", icon: "i-ep-link" },
  { action: "git", label: "连接 Git 仓库", icon: "i-ep-refresh" },
];
const start = async (action: string) => {
  loading.value = true;
  try {
    await request.post("/settings/onboarding/done");
    await router.push({
      name: action === "git" ? "git" : "tasks",
      query: action === "import" ? { action: "import" } : {},
    });
    await nextTick();
    if (action === "create") workspace.openTaskCreateWindow();
  } finally {
    loading.value = false;
  }
};
</script>
<style scoped>
.onboarding-actions {
  border-block: 1px solid var(--border-light);
}
.onboarding-actions button {
  display: flex;
  align-items: center;
  gap: 16px;
  width: 100%;
  min-height: 64px;
  text-align: left;
  color: var(--text-default);
  font-size: 15px;
  border-radius: 6px;
}
.onboarding-actions button + button {
  border-top: 1px solid var(--border-light);
}
.onboarding-actions button:hover {
  background: var(--bg-soft);
}
.onboarding-actions button:focus-visible {
  outline: 2px solid var(--brand-primary);
}
</style>
