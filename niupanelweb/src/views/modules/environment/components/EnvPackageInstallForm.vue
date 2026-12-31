<template>
  <form
    class="dependency-install-form"
    aria-label="安装依赖"
    @submit.prevent="submit"
  >
    <label class="sr-only" for="environment-package-list">安装依赖名称</label>
    <div class="dependency-install-controls">
      <el-input
        id="environment-package-list"
        ref="inputRef"
        :model-value="packageText"
        :disabled="busy"
        type="textarea"
        :autosize="{ minRows: 1, maxRows: 4 }"
        resize="none"
        :placeholder="placeholder"
        :title="`${help} Ctrl / ⌘ + Enter 安装`"
        aria-describedby="environment-package-help environment-package-status"
        :aria-invalid="Boolean(validationError)"
        spellcheck="false"
        autocapitalize="off"
        autocorrect="off"
        class="dependency-install-input modern-input"
        @update:model-value="emit('update:packageText', String($event))"
        @keydown.ctrl.enter.prevent="submit"
        @keydown.meta.enter.prevent="submit"
      />
      <el-button
        native-type="submit"
        type="primary"
        class="dependency-install-submit"
        :loading="installing"
        :disabled="!canSubmit"
      >
        <span v-if="!installing" class="i-ep-plus mr-1" aria-hidden="true" />
        {{
          installing
            ? "提交中…"
            : packageCount > 1
              ? `安装 ${packageCount} 项`
              : "安装"
        }}
      </el-button>
    </div>
    <p id="environment-package-help" class="sr-only">
      {{ help }} Ctrl / ⌘ + Enter 安装。
    </p>
    <p
      id="environment-package-status"
      :role="validationError ? 'alert' : 'status'"
      :class="
        validationError
          ? 'mb-0 mt-1.5 break-words text-xs leading-5 text-rose-600 dark:text-rose-400'
          : 'sr-only'
      "
    >
      {{ validationError || (packageCount ? `已识别 ${packageCount} 个依赖` : "") }}
    </p>
  </form>
</template>

<script setup lang="ts">
import { computed, ref } from "vue";
import type { Env } from "@/types";
import type { InputInstance } from "element-plus";

const props = defineProps<{
  env?: Env | null;
  installing: boolean;
  busy: boolean;
  packageText: string;
  packageCount: number;
  validationError: string;
}>();

const emit = defineEmits<{
  (event: "install"): void;
  (event: "update:packageText", value: string): void;
}>();

const inputGuide = computed(() => {
  switch (props.env?.env_type) {
    case "node":
      return {
        help: "空格或换行分隔，支持 @ 版本号。",
        placeholder: "输入包名（如 axios dayjs），支持多行",
      };
    case "sh":
      return {
        help: "空格或换行分隔 Linux 软件包名。",
        placeholder: "输入 apt 软件包名（如 curl jq），支持多行",
      };
    default:
      return {
        help: "每行一个包，支持版本约束。",
        placeholder: "输入包名（如 requests==2.32.3），支持多行粘贴",
      };
  }
});

const help = computed(() => inputGuide.value.help);
const placeholder = computed(() => inputGuide.value.placeholder);
const canSubmit = computed(
  () =>
    !props.busy &&
    Boolean(props.env) &&
    props.packageCount > 0 &&
    !props.validationError,
);

const submit = () => {
  if (canSubmit.value) emit("install");
};

const inputRef = ref<InputInstance>();
defineExpose({
  focus: () => {
    inputRef.value?.textarea?.scrollIntoView({ block: "center" });
    inputRef.value?.focus();
  },
});
</script>

<style scoped>
.dependency-install-form {
  min-width: 0;
  width: 100%;
  flex: 1;
}

.dependency-install-controls {
  display: flex;
  align-items: flex-start;
  gap: 8px;
}

.dependency-install-input {
  min-width: 0;
  flex: 1;
}

.dependency-install-submit {
  flex-shrink: 0;
  min-height: 36px;
  padding-inline: 14px;
}

.dependency-install-input :deep(.el-textarea__inner) {
  min-height: 36px !important;
  padding: 7px 11px;
  font-family: var(--font-mono);
  font-size: 13px !important;
  line-height: 20px;
}

.dependency-install-input :deep(.el-textarea__inner[aria-invalid="true"]) {
  box-shadow: 0 0 0 1px var(--el-color-danger) inset !important;
}

@media (max-width: 768px) {
  .dependency-install-input :deep(.el-textarea__inner) {
    min-height: 44px !important;
    padding: 10px 12px;
    font-size: 15px !important;
    line-height: 22px;
  }

  .dependency-install-submit {
    min-height: 44px;
  }
}
</style>
