<template>
  <ResponsiveDialog
    v-model:visible="visible"
    :title="title"
    desktop-size="md"
    content-preset="form"
    :show-close="!submitting"
    :close-on-click-modal="false"
    :close-on-press-escape="!submitting"
    append-to-body
  >
    <div class="flex min-h-48 flex-col gap-4" v-loading="loading">
      <div v-if="error" role="alert" class="rounded-md border border-light p-4 text-sm text-secondary">
        <p>{{ error }}</p>
        <el-button class="mt-3" @click="loadCurrentSettings">重新加载</el-button>
      </div>
      <el-form v-else label-position="top" :disabled="loading || submitting || !settings">
        <el-form-item :label="packageLabel">
          <div class="w-full">
            <EnvMirrorPresetSelect :is-mobile="appStore.isMobile" v-model="form.package_url" :presets="packagePresets" :disabled="Boolean(settings?.package_override)" />
            <el-input v-model="form.package_url" aria-label="软件源地址" placeholder="https://..." :disabled="Boolean(settings?.package_override)" />
            <p v-if="filterType === 'sh'" class="mt-2 text-xs leading-5 text-secondary">将直接更新容器/系统内的 APT 软件源（自动同步安全更新源并保留第三方仓库），下次安装时生效。</p>
            <p v-else-if="settings?.package_override" class="mt-2 break-all text-xs text-secondary">当前源由环境变量 {{ settings.package_override }} 覆盖。如需在面板中修改，请移除该环境变量并重启服务。</p>
          </div>
        </el-form-item>
        <el-form-item v-if="filterType !== 'sh'" :label="filterType === 'python' ? 'Python 解释器下载源' : 'Node.js 运行时下载源'">
          <div class="w-full">
            <EnvMirrorPresetSelect :is-mobile="appStore.isMobile" v-model="form.runtime_url" :presets="runtimePresets" :disabled="Boolean(settings?.runtime_override)" />
            <el-input v-model="form.runtime_url" aria-label="运行时下载源地址" placeholder="https://..." :disabled="Boolean(settings?.runtime_override)" />
            <p v-if="settings?.runtime_override" class="mt-2 break-all text-xs text-secondary">当前源由环境变量 {{ settings.runtime_override }} 覆盖。如需在面板中修改，请移除该环境变量并重启服务。</p>
          </div>
        </el-form-item>
        <p v-if="settings && validationError" role="status" class="text-xs text-rose-600 dark:text-rose-400">{{ validationError }}</p>
      </el-form>
    </div>
    <template #footer>
      <el-button :disabled="submitting" @click="visible = false">取消</el-button>
      <el-button type="primary" :loading="submitting" :disabled="loading || !settings || Boolean(validationError)" @click="handleSubmit">
        {{ filterType === "sh" ? "保存" : "保存全部" }}
      </el-button>
    </template>
  </ResponsiveDialog>
</template>

<script setup lang="ts">
import { useAppStore } from "@/stores/app";
import { useMobileBackCloseAction } from "@/composables/useMobileBackCloseAction";
import { computed, toRef, watch } from "vue";
import { NODE_MIRRORS, NODE_DIST_MIRRORS, PYTHON_MIRRORS, PYTHON_RUNTIME_MIRRORS, SHELL_MIRRORS } from "@/constants/mirrors";
import { useEnvMirrorSettings } from "../composables/useEnvMirrorSettings";
import type { EnvType } from "@/types";
import EnvMirrorPresetSelect from "./EnvMirrorPresetSelect.vue";
import ResponsiveDialog from "@/components/common/ResponsiveDialog.vue";

const props = defineProps<{ modelValue?: boolean; filterType: EnvType }>();
const emit = defineEmits<{ (event: "update:modelValue", value: boolean): void }>();
const appStore = useAppStore();
const visible = computed({ get: () => Boolean(props.modelValue), set: value => { if (!submitting.value) emit("update:modelValue", value); } });
const { form, title, settings, error, loading, submitting, validationError, loadCurrentSettings, handleSubmit, cancelLoad } = useEnvMirrorSettings({ filterType: toRef(props, "filterType"), onClose: () => emit("update:modelValue", false) });
const packageLabel = computed(() => props.filterType === "sh" ? "Linux 软件源（APT）" : props.filterType === "python" ? "Python 包下载源（PyPI）" : "Node.js 包下载源（npm Registry）");
const packagePresets = computed(() => props.filterType === "sh" ? SHELL_MIRRORS : props.filterType === "node" ? NODE_MIRRORS : PYTHON_MIRRORS);
const runtimePresets = computed(() => props.filterType === "node" ? NODE_DIST_MIRRORS : PYTHON_RUNTIME_MIRRORS);
watch(() => [props.modelValue, props.filterType], () => {
  if (props.modelValue) void loadCurrentSettings();
  else cancelLoad();
}, { immediate: true });
useMobileBackCloseAction({ appStore: useAppStore(), visible, close: () => { if (submitting.value) return false; visible.value = false; } });
</script>
