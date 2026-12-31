<template>
  <ResponsiveDialog
    v-model:visible="visible"
    :title="dialogTitle"
    desktop-size="lg"
    content-preset="workspace"
    size="100%"
    destroy-on-close
    :close-on-click-modal="false"
    append-to-body
  >
    <template #header-actions>
      <button
        type="button"
        class="mobile-touch-target h-8 w-8 cursor-pointer rounded-md text-secondary flex-center transition-colors hover:bg-soft hover:text-default disabled:opacity-45"
        title="刷新依赖列表"
        aria-label="刷新依赖列表"
        :disabled="loading"
        @click="loadPackages()"
      >
        <span
          :class="['i-ep-refresh text-[15px]', loading ? 'animate-spin' : '']"
          aria-hidden="true"
        ></span>
      </button>
    </template>

    <div class="dependency-manager-shell custom-scrollbar">
      <div
        v-if="restoringJobs || jobRestoreError"
        class="flex shrink-0 items-center gap-2 border-b border-light bg-subtle px-4 py-2 text-xs text-secondary"
        role="status"
      >
        <span class="flex-1">{{ jobRestoreError || "正在同步安装状态…" }}</span>
        <button
          v-if="jobRestoreError"
          class="min-h-8 px-2 font-medium text-primary"
          type="button"
          @click="restoreJobs"
        >
          重试
        </button>
      </div>

      <section class="dependency-manager-library" aria-label="已安装依赖">
        <div class="dependency-manager-toolbar">
          <EnvPackageInstallForm
            ref="installFormRef"
            v-model:package-text="installForm.packages"
            :env="env"
            :busy="busy"
            :installing="installing"
            :package-count="parsedInput.packages.length"
            :validation-error="parsedInput.error"
            @install="handleInstallPackages"
          />
        </div>

        <section
          v-if="currentJob"
          class="dependency-manager-job"
          aria-label="最近的依赖操作"
        >
          <div
            class="flex min-w-0 flex-1 flex-wrap items-center gap-x-2.5 gap-y-1"
            role="status"
          >
            <span
              class="inline-flex items-center gap-1.5 text-xs font-semibold"
              :class="jobAppearance.color"
            >
              <span
                :class="jobAppearance.icon"
                class="shrink-0"
                aria-hidden="true"
              ></span>
              {{ jobStatusLabel }}
            </span>
            <span
              class="min-w-0 truncate text-xs text-secondary"
              :title="currentJob.name"
            >
              {{ currentJob.name }}
            </span>
          </div>
          <button
            type="button"
            class="dependency-job-log-btn"
            @click="showJobLog"
          >
            查看日志
          </button>
        </section>

        <div
          v-if="!loadError && (packages.length > 0 || filterQuery)"
          class="dependency-filter-strip"
        >
          <label class="dependency-filter-input">
            <span class="i-ep-search text-xs text-muted" aria-hidden="true" />
            <input
              v-model.trim="filterQuery"
              type="search"
              aria-label="筛选已安装依赖"
              placeholder="筛选已安装依赖"
            />
          </label>
          <span
            class="shrink-0 text-xs tabular-nums text-muted"
            role="status"
          >
            {{ packageStatusLabel }}
          </span>
        </div>

        <div
          v-if="loadError"
          class="dependency-manager-load-error"
          role="alert"
        >
          <span
            class="i-ep-warning text-2xl text-muted"
            aria-hidden="true"
          ></span>
          <p class="mt-2 text-sm text-secondary">{{ loadError }}</p>
          <el-button class="mt-3" @click="loadPackages()">重试</el-button>
        </div>

        <EnvPackageList
          v-else
          :loading="loading"
          :busy="busy"
          :packages="filteredPackages"
          :filtered="Boolean(filterQuery)"
          :uninstalling-package="uninstallingPackage"
          @install="installFormRef?.focus()"
          @clear-filter="filterQuery = ''"
          @uninstall="handleUninstallPackage"
        />
      </section>
    </div>
  </ResponsiveDialog>
</template>

<script setup lang="ts">
import { useMobileBackCloseAction } from "@/composables/useMobileBackCloseAction";
import { useAppStore } from "@/stores/app";
import { computed, ref, watch } from "vue";
import type { Env } from "@/types";
import ResponsiveDialog from "../../../../components/common/ResponsiveDialog.vue";
import EnvPackageInstallForm from "./EnvPackageInstallForm.vue";
import EnvPackageList from "./EnvPackageList.vue";
import { useEnvPackageManager } from "../composables/useEnvPackageManager";

const props = withDefaults(
  defineProps<{
    modelValue?: boolean;
    env?: Env | null;
  }>(),
  {
    modelValue: false,
    env: null,
  },
);

const emit = defineEmits<{
  (event: "update:modelValue", value: boolean): void;
  (event: "show-log", id: number | string, name: string): void;
}>();

const visible = computed({
  get: () => props.modelValue,
  set: (value) => emit("update:modelValue", value),
});

const {
  busy,
  currentJob,
  jobStatusLabel,
  showJobLog,
  parsedInput,
  loadError,
  restoringJobs,
  jobRestoreError,
  restoreJobs,
  dialogTitle,
  handleInstallPackages,
  handleUninstallPackage,
  installForm,
  installing,
  loadPackages,
  loading,
  packages,
  uninstallingPackage,
} = useEnvPackageManager({
  env: () => props.env,
  isVisible: visible,
  onShowLog: (id, name) => emit("show-log", id, name),
});

const installFormRef = ref<InstanceType<typeof EnvPackageInstallForm>>();
const filterQuery = ref("");

watch(
  () => [visible.value, props.env?.name],
  () => {
    filterQuery.value = "";
  },
);

const filteredPackages = computed(() => {
  const q = filterQuery.value.toLowerCase();
  if (!q) return packages.value;
  return packages.value.filter(
    (pkg) =>
      pkg.name.toLowerCase().includes(q) ||
      pkg.version.toLowerCase().includes(q),
  );
});

const packageStatusLabel = computed(() => {
  if (loading.value) return "更新中…";
  if (loadError.value) return "加载失败";
  if (filterQuery.value) {
    return `${filteredPackages.value.length} / ${packages.value.length} 项`;
  }
  return `${packages.value.length} 项`;
});

const jobAppearance = computed(() => {
  const job = currentJob.value;
  if (job?.pollError || job?.status === "Failed") {
    return { icon: "i-ep-warning", color: "text-rose-600 dark:text-rose-400" };
  }
  if (job?.status === "Pending" || job?.status === "Running") {
    return {
      icon: "i-ep-loading animate-spin motion-reduce:animate-none",
      color: "text-primary",
    };
  }
  if (job?.status === "Success" || job?.status === "Finished") {
    return {
      icon: "i-ep-circle-check",
      color: "text-emerald-600 dark:text-emerald-400",
    };
  }
  return { icon: "i-ep-info-filled", color: "text-secondary" };
});

useMobileBackCloseAction({
  appStore: useAppStore(),
  visible,
  close: () => {
    visible.value = false;
  },
});
</script>

<style scoped>
.dependency-manager-shell {
  display: flex;
  min-height: 0;
  flex: 1;
  flex-direction: column;
  overflow-y: auto;
  background: var(--bg-card);
}

.dependency-manager-library {
  display: flex;
  min-width: 0;
  flex: 1 0 auto;
  flex-direction: column;
  padding-bottom: env(safe-area-inset-bottom, 0px);
}

.dependency-manager-toolbar {
  display: flex;
  flex-shrink: 0;
  padding: 12px 16px;
  border-bottom: 1px solid var(--border-light);
  background: var(--bg-subtle);
}

.dependency-manager-job {
  display: flex;
  flex-shrink: 0;
  align-items: center;
  gap: 12px;
  min-height: 40px;
  padding: 6px 16px;
  border-bottom: 1px solid var(--border-light);
  background: var(--accent-subtle-bg);
}

.dependency-job-log-btn {
  display: inline-flex;
  align-items: center;
  justify-content: center;
  min-height: 28px;
  padding: 0 10px;
  border: 1px solid var(--accent-subtle-border);
  border-radius: 6px;
  background: var(--bg-card);
  color: var(--accent-subtle-text);
  font-size: 12px;
  font-weight: 500;
  flex-shrink: 0;
  transition: background-color 0.14s ease;
}

.dependency-job-log-btn:hover {
  background: var(--bg-subtle);
}

.dependency-filter-strip {
  display: flex;
  flex-shrink: 0;
  align-items: center;
  justify-content: space-between;
  gap: 12px;
  min-height: 40px;
  padding: 0 16px;
  border-bottom: 1px solid var(--border-light);
  background: var(--bg-card);
}

.dependency-filter-input {
  display: flex;
  flex: 1;
  min-width: 0;
  align-items: center;
  gap: 8px;
}

.dependency-filter-input input {
  width: 100%;
  min-width: 0;
  height: 36px;
  border: 0;
  outline: none;
  background: transparent;
  color: var(--text-default);
  font-size: 13px;
}

.dependency-filter-input input::placeholder {
  color: var(--text-muted);
}

.dependency-manager-load-error {
  display: flex;
  min-height: 200px;
  flex: 1;
  flex-direction: column;
  align-items: center;
  justify-content: center;
  padding: 24px;
  text-align: center;
}

@media (max-width: 768px) {
  .dependency-job-log-btn {
    min-height: 36px;
  }

  .dependency-filter-input input {
    height: 44px;
  }
}

@media (min-width: 769px) {
  .dependency-manager-shell {
    max-height: min(640px, calc(var(--app-viewport-height) - 96px));
    overflow: hidden;
  }

  .dependency-manager-library {
    min-height: 0;
    flex: 1 1 auto;
    overflow: hidden;
  }
}
</style>
