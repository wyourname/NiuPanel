<template>
  <ResponsiveDialog
    v-model:visible="visible"
    title="创建运行环境"
    desktop-size="sm"
    content-preset="form"
    size="auto"
    destroy-on-close
    :show-close="!loading"
    :close-on-click-modal="false"
    :close-on-press-escape="!loading"
    append-to-body
  >
    <el-form
      ref="formRef"
      :model="form"
      :rules="rules"
      label-position="top"
      hide-required-asterisk
      :disabled="loading"
      class="env-create-form"
      @submit.prevent="handleSubmit"
    >
      <el-form-item label="运行时" prop="envType" class="!mb-5">
        <div
          class="env-type-grid"
          role="radiogroup"
          aria-label="运行环境类型"
        >
          <button
            v-for="item in envTypeOptions"
            :key="item.value"
            type="button"
            role="radio"
            :aria-checked="form.envType === item.value"
            class="env-type-option"
            :class="{ 'is-active': form.envType === item.value }"
            :disabled="loading"
            @click="selectEnvType(item.value)"
          >
            <span :class="item.icon" class="text-[18px]" aria-hidden="true" />
            <span>{{ item.label }}</span>
          </button>
        </div>
      </el-form-item>

      <el-form-item label="版本号" prop="version" class="!mb-0">
        <el-input
          ref="versionInputRef"
          v-model.trim="form.version"
          :placeholder="activePreset.placeholder"
          autocomplete="off"
          clearable
          class="modern-input env-version-input"
          @input="formRef?.clearValidate('version')"
          @keyup.enter="handleSubmit"
        >
          <template #prefix>
            <span class="font-mono text-xs text-muted">v</span>
          </template>
        </el-input>

        <div
          class="env-version-presets"
          role="group"
          aria-label="常用版本"
        >
          <button
            v-for="ver in activePreset.versions"
            :key="ver"
            type="button"
            class="env-version-chip"
            :class="{ 'is-active': normalizedVersion === ver }"
            :aria-pressed="normalizedVersion === ver"
            :disabled="loading"
            @click="pickVersion(ver)"
          >
            {{ ver }}
          </button>
        </div>
      </el-form-item>
    </el-form>

    <template #footer>
      <el-button :disabled="loading" @click="visible = false">取消</el-button>
      <el-button
        native-type="button"
        type="primary"
        :loading="loading"
        :disabled="!normalizedVersion"
        @click="handleSubmit"
      >
        {{ form.envType === "node" ? "安装版本" : "创建环境" }}
      </el-button>
    </template>
  </ResponsiveDialog>
</template>

<script setup lang="ts">
import { useMobileBackCloseAction } from "@/composables/useMobileBackCloseAction";
import { useAppStore } from "@/stores/app";
import { computed, nextTick, reactive, ref, watch } from "vue";
import {
  ElMessage,
  type FormInstance,
  type FormRules,
  type InputInstance,
} from "element-plus";
import * as envApi from "../../../../api/environment";
import ResponsiveDialog from "../../../../components/common/ResponsiveDialog.vue";
import type { InstallableEnvType } from "@/types";

const envTypeOptions = [
  { label: "Python", value: "python", icon: "i-logos-python" },
  { label: "Node.js", value: "node", icon: "i-logos-nodejs-icon" },
] as const;

const versionPresets: Record<
  InstallableEnvType,
  { placeholder: string; versions: readonly string[]; pattern: RegExp; error: string }
> = {
  python: {
    placeholder: "例如 3.12",
    versions: ["3.13", "3.12", "3.11", "3.10"],
    pattern: /^\d+(?:\.\d+){0,2}$/,
    error: "请输入有效的 Python 版本号（如 3.12）",
  },
  node: {
    placeholder: "例如 22.23.1",
    versions: ["24.15.0", "22.23.1", "20.19.0"],
    pattern: /^\d+\.\d+\.\d+$/,
    error: "Node.js 需填写完整三段版本号（如 22.23.1）",
  },
};

const props = withDefaults(
  defineProps<{
    modelValue?: boolean;
    defaultEnvType?: InstallableEnvType;
  }>(),
  {
    modelValue: false,
    defaultEnvType: "python",
  },
);

const emit = defineEmits<{
  (event: "update:modelValue", value: boolean): void;
  (event: "show-log", id: number | string, name: string): void;
}>();

const visible = ref(false);
const loading = ref(false);
const drafts = reactive<Record<InstallableEnvType, string>>({
  python: "",
  node: "",
});
const form = reactive<{ version: string; envType: InstallableEnvType }>({
  version: "",
  envType: "python",
});
const formRef = ref<FormInstance | null>(null);
const versionInputRef = ref<InputInstance | null>(null);

const activePreset = computed(() => versionPresets[form.envType]);
const normalizedVersion = computed(() =>
  form.version.trim().replace(/^v/i, ""),
);

const rules = computed<FormRules>(() => ({
  version: [
    { required: true, message: "请输入版本号", trigger: "submit" },
    {
      validator: (_rule, value, callback) => {
        const clean = String(value || "").trim().replace(/^v/i, "");
        if (!clean) return callback();
        if (!activePreset.value.pattern.test(clean)) {
          callback(new Error(activePreset.value.error));
          return;
        }
        callback();
      },
      trigger: "submit",
    },
  ],
}));

const selectEnvType = (nextType: InstallableEnvType) => {
  if (form.envType === nextType) return;
  drafts[form.envType] = form.version;
  form.envType = nextType;
  form.version = drafts[nextType];
  formRef.value?.clearValidate("version");
};

const pickVersion = (ver: string) => {
  form.version = ver;
  drafts[form.envType] = ver;
  formRef.value?.clearValidate("version");
};

watch(
  () => props.modelValue,
  (val: boolean) => {
    visible.value = val;
    if (val) {
      drafts.python = "";
      drafts.node = "";
      form.envType = props.defaultEnvType;
      form.version = "";
      void nextTick(() => {
        formRef.value?.clearValidate();
        versionInputRef.value?.focus();
      });
    }
  },
  { immediate: true },
);

watch(visible, (val: boolean) => emit("update:modelValue", val));

const handleSubmit = async () => {
  if (!formRef.value || loading.value) return;
  loading.value = true;
  try {
    const valid = await formRef.value.validate().catch(() => false);
    if (!valid) return;
    const type = form.envType;
    const version = normalizedVersion.value;
    const res = await envApi.createEnvironment({ version }, type);
    ElMessage.success("创建任务已提交");
    visible.value = false;
    emit(
      "show-log",
      res.data,
      `${type === "node" ? "安装 Node.js" : "创建 Python"} ${version}`,
    );
  } catch {
    // Preserve selected runtime and version for retry.
  } finally {
    loading.value = false;
  }
};

useMobileBackCloseAction({
  appStore: useAppStore(),
  visible,
  close: () => {
    if (loading.value) return false;
    visible.value = false;
  },
});
</script>

<style scoped>
.env-create-form :deep(.el-form-item__label) {
  padding-bottom: 6px;
  font-size: 12px !important;
  font-weight: 500;
  color: var(--text-secondary);
}
.env-type-grid {
  display: grid;
  width: 100%;
  grid-template-columns: repeat(2, minmax(0, 1fr));
  gap: 8px;
}
.env-type-option {
  display: inline-flex;
  align-items: center;
  justify-content: center;
  gap: 8px;
  min-height: 44px;
  padding: 0 14px;
  border: 1px solid var(--border-light);
  border-radius: 8px;
  background: var(--bg-subtle);
  color: var(--text-secondary);
  font-size: 13.5px;
  font-weight: 500;
  transition:
    background-color 0.14s ease,
    border-color 0.14s ease,
    color 0.14s ease;
}
.env-type-option:hover:not(:disabled) {
  background: var(--bg-card);
  border-color: var(--border-base);
  color: var(--text-default);
}
.env-type-option.is-active {
  background: var(--accent-subtle-bg);
  border-color: var(--accent-subtle-border);
  color: var(--accent-subtle-text);
  font-weight: 600;
}
.env-version-input :deep(.el-input__wrapper) {
  min-height: 38px;
}
.env-version-input :deep(.el-input__inner) {
  font-family: var(--font-mono);
  font-variant-numeric: tabular-nums;
}
.env-version-presets {
  display: flex;
  flex-wrap: wrap;
  gap: 6px;
  margin-top: 10px;
}
.env-version-chip {
  display: inline-flex;
  align-items: center;
  justify-content: center;
  min-height: 28px;
  padding: 0 10px;
  border: 1px solid var(--border-light);
  border-radius: 6px;
  background: var(--bg-subtle);
  color: var(--text-secondary);
  font-family: var(--font-mono);
  font-size: 12px;
  font-weight: 500;
  font-variant-numeric: tabular-nums;
  transition:
    background-color 0.14s ease,
    border-color 0.14s ease,
    color 0.14s ease;
}
.env-version-chip:hover:not(:disabled) {
  background: var(--bg-card);
  border-color: var(--border-base);
  color: var(--text-default);
}
.env-version-chip.is-active {
  background: var(--accent-subtle-bg);
  border-color: var(--accent-subtle-border);
  color: var(--accent-subtle-text);
  font-weight: 600;
}
@media (max-width: 768px) {
  .env-version-input :deep(.el-input__wrapper) {
    min-height: 44px;
  }
  .env-version-chip {
    min-height: 36px;
    padding: 0 12px;
  }
}
</style>
