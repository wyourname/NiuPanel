<script setup lang="ts">
import { useAppStore } from "../../../../stores/app";
import { useHaptics } from "../../../../composables/useHaptics";
import { environmentLabel } from "../composables/packageInput";
import type { Env } from "@/types";

defineProps<{
  data: Env[];
  loading?: boolean;
}>();

const emit = defineEmits<{
  (event: "view-logs", env: Env): void;
  (event: "manage-packages", env: Env): void;
  (event: "delete", env: Env): void;
  (event: "create", env: Env): void;
  (event: "set-default", env: Env): void;
}>();
const appStore = useAppStore();
const haptics = useHaptics();
const isNodeDefault = (env: Env) =>
  env.env_type === "node" &&
  (env.path === "System Default" || env.path === "Active Default (Global)");

const getSummary = (env: Env) => {
  if (env.env_type === "sh") return "apt";
  if (env.env_type === "node") {
    if (!env.is_installed) {
      return env.recorded_packages
        ? `${env.recorded_packages} 个已记录依赖`
        : "";
    }
    if (isNodeDefault(env)) return "系统默认版本";
    if (env.path === "Installed") return "已安装";
    return env.path || (env.version ? `v${env.version}` : "");
  }
  if (env.is_installed) {
    return env.path || "";
  }
  return env.recorded_packages ? `${env.recorded_packages} 个已记录依赖` : "";
};

const handlePackages = (env: Env) => {
  haptics.impact();
  emit("manage-packages", env);
};

const handleDelete = (env: Env) => {
  haptics.notification();
  emit("delete", env);
};

const handleCreate = (env: Env) => {
  haptics.impact();
  emit("create", env);
};

type MobileEnvCommand = {
  action: "packages" | "default" | "restore" | "delete";
  env: Env;
};

const handleMobileCommand = ({ action, env }: MobileEnvCommand) => {
  if (action === "packages") handlePackages(env);
  else if (action === "default") emit("set-default", env);
  else if (action === "restore") handleCreate(env);
  else handleDelete(env);
};
</script>

<template>
  <div class="flex-1 overflow-hidden relative flex flex-col">
    <div
      v-if="!appStore.isMobile"
      v-loading="loading"
      class="flex-1 overflow-y-auto custom-scrollbar"
    >
      <div
        v-if="data.length === 0"
        class="h-full min-h-[320px] flex-col-center text-muted opacity-60"
      >
        <span class="text-sm font-semibold">当前类型还没有运行环境</span>
      </div>

      <div v-else class="divide-y divide-light">
        <div
          v-for="row in data"
          :key="row.name"
          class="environment-row flex items-center gap-3 px-4 py-3 transition-colors hover:bg-subtle"
        >
          <div
            class="environment-row-icon h-9 w-9 shrink-0 rounded-lg border border-light bg-subtle flex-center text-primary"
          >
            <div
              :class="
                row.env_type === 'python'
                  ? 'i-logos-python'
                  : row.env_type === 'node'
                    ? 'i-logos-nodejs-icon'
                    : 'i-carbon-terminal'
              "
              class="text-lg"
            ></div>
          </div>

          <div
            class="environment-row-details min-w-0 flex flex-1 flex-col justify-center"
          >
            <div class="flex flex-wrap items-center gap-2 leading-5">
              <span
                class="min-w-0 break-all text-[13.5px] font-semibold text-default"
              >
                {{ environmentLabel(row) }}
              </span>
              <span
                v-if="isNodeDefault(row)"
                class="inline-flex items-center rounded-full bg-[var(--success-subtle-bg)] px-2 py-0.5 text-xs font-medium text-[var(--success-subtle-text)]"
              >
                默认
              </span>
              <span
                v-if="!row.is_installed"
                class="inline-flex items-center rounded-full bg-[var(--danger-subtle-bg)] px-2 py-0.5 text-xs font-medium text-[var(--danger-subtle-text)]"
              >
                未安装
              </span>
            </div>

            <div
              v-if="getSummary(row)"
              class="mt-0.5 truncate font-mono text-[11.5px] leading-5 text-muted"
            >
              {{ getSummary(row) }}
            </div>
          </div>

          <div
            class="environment-row-actions flex shrink-0 items-center gap-1"
          >
            <button
              v-if="row.is_installed"
              type="button"
              class="environment-row-action h-8 cursor-pointer rounded-md border border-transparent px-2.5 text-xs font-medium text-secondary flex-center gap-1.5 transition-colors hover:border-light hover:bg-card hover:text-default"
              @click="handlePackages(row)"
            >
              <div class="i-ep-box"></div>
              包管理
            </button>
            <button
              v-if="
                row.env_type === 'node' &&
                row.is_installed &&
                !isNodeDefault(row)
              "
              type="button"
              class="environment-row-action h-8 cursor-pointer rounded-md border border-transparent px-2.5 text-xs font-medium text-secondary flex-center gap-1.5 transition-colors hover:border-light hover:bg-card hover:text-default"
              @click="emit('set-default', row)"
            >
              <div class="i-ep-aim"></div>
              设为默认
            </button>
            <button
              v-if="row.env_type !== 'sh' && !row.is_installed"
              type="button"
              class="environment-row-action h-8 cursor-pointer rounded-md border border-transparent px-2.5 text-xs font-medium text-secondary flex-center gap-1.5 transition-colors hover:border-light hover:bg-card hover:text-default"
              @click="handleCreate(row)"
            >
              <div class="i-ep-refresh"></div>
              恢复安装
            </button>
            <button
              v-if="row.env_type === 'python' || row.env_type === 'node'"
              type="button"
              class="environment-row-action h-8 cursor-pointer rounded-md px-2.5 text-xs font-medium text-rose-600 flex-center gap-1.5 transition-colors hover:bg-rose-500/10 dark:text-rose-300"
              @click="handleDelete(row)"
            >
              <div class="i-ep-delete"></div>
              删除
            </button>
          </div>
        </div>
      </div>
    </div>

    <div v-else class="flex-1 overflow-y-auto custom-scrollbar">
      <div
        v-if="data.length === 0 && !loading"
        class="h-60 flex-col-center text-muted opacity-50 select-none"
      >
        <div class="i-ep-box text-5xl mb-4"></div>
        <span class="text-sm font-semibold">当前类型还没有运行环境</span>
      </div>

      <div
        v-else
        class="divide-y divide-light/70 border-b border-light/70 bg-card"
      >
        <article v-for="env in data" :key="env.name" class="px-4 py-3">
          <div class="flex min-w-0 items-start gap-3">
            <div
              class="h-10 w-10 shrink-0 rounded-md border border-light/70 bg-base/70 flex-center"
            >
              <div
                :class="
                  env.env_type === 'python'
                    ? 'i-logos-python'
                    : env.env_type === 'node'
                      ? 'i-logos-nodejs-icon'
                      : 'i-carbon-terminal'
                "
                class="text-2xl"
              ></div>
            </div>

            <div class="min-w-0 flex-1">
              <div class="flex flex-wrap items-center gap-2">
                <h3 class="m-0 truncate text-[13px] font-semibold text-default">
                  {{ environmentLabel(env) }}
                </h3>
                <span
                  v-if="isNodeDefault(env)"
                  class="rounded-full bg-[var(--success-subtle-bg)] px-2 py-0.5 text-xs font-medium text-[var(--success-subtle-text)]"
                  >默认</span
                >
                <span
                  v-if="!env.is_installed"
                  class="rounded-full bg-[var(--danger-subtle-bg)] px-2 py-0.5 text-xs font-medium text-[var(--danger-subtle-text)]"
                  >未安装</span
                >
              </div>
              <p
                v-if="getSummary(env)"
                class="mt-1 truncate font-mono text-xs leading-5 text-muted"
              >
                {{ getSummary(env) }}
              </p>
            </div>

            <el-dropdown trigger="click" @command="handleMobileCommand">
              <button
                type="button"
                class="h-11 w-11 shrink-0 rounded-md text-secondary flex-center transition-colors hover:bg-soft hover:text-default"
                title="环境操作"
                aria-label="环境操作"
              >
                <span class="i-ep-more-filled"></span>
              </button>
              <template #dropdown>
                <el-dropdown-menu>
                  <el-dropdown-item
                    v-if="env.is_installed"
                    :command="{ action: 'packages', env }"
                  >
                    <span class="i-ep-box mr-2"></span>包管理
                  </el-dropdown-item>
                  <el-dropdown-item
                    v-if="
                      env.env_type === 'node' &&
                      env.is_installed &&
                      !isNodeDefault(env)
                    "
                    :command="{ action: 'default', env }"
                  >
                    <span class="i-ep-aim mr-2"></span>设为默认
                  </el-dropdown-item>
                  <el-dropdown-item
                    v-if="env.env_type !== 'sh' && !env.is_installed"
                    :command="{ action: 'restore', env }"
                  >
                    <span class="i-ep-refresh mr-2"></span>恢复安装
                  </el-dropdown-item>
                  <el-dropdown-item
                    v-if="env.env_type === 'python' || env.env_type === 'node'"
                    divided
                    :command="{ action: 'delete', env }"
                  >
                    <span class="i-ep-delete mr-2 text-rose-500"></span>
                    <span class="text-rose-600">删除环境</span>
                  </el-dropdown-item>
                </el-dropdown-menu>
              </template>
            </el-dropdown>
          </div>
        </article>
      </div>
    </div>
  </div>
</template>

<style scoped>
.environment-row-action:focus-visible {
  outline: 2px solid var(--el-color-primary);
  outline-offset: 2px;
}
</style>
