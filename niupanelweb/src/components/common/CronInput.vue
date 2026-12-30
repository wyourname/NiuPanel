<template>
  <div class="cron-input-container flex flex-col gap-3">
    <el-select
      :model-value="selectedPreset"
      aria-label="执行计划"
      placeholder="选择预设，或自定义 Cron"
      @update:model-value="selectPreset"
    >
      <el-option v-if="allowManual" label="仅手动运行" value="" />
      <el-option
        v-for="preset in presets"
        :key="preset.value"
        :label="preset.label"
        :value="preset.value"
      />
      <el-option label="自定义 Cron" value="custom" />
    </el-select>
    <el-input
      v-if="customEditor"
      v-model="internalValue"
      aria-label="Cron 表达式"
      placeholder="分 时 日 月 周"
      class="font-mono"
      clearable
      @input="handleInput"
    />
    <p
      class="text-xs leading-5"
      :class="
        parseResult.valid
          ? 'text-secondary'
          : 'text-rose-600 dark:text-rose-400'
      "
    >
      {{ parseResult.description }}
    </p>
    <div
      v-if="parseResult.nextRuns.length"
      class="text-xs leading-6 text-muted"
    >
      <span>接下来 · {{ timezone }}</span>
      <div class="flex flex-wrap gap-x-4">
        <span
          v-for="time in parseResult.nextRuns"
          :key="time"
          class="tabular-nums"
          >{{ time }}</span
        >
      </div>
    </div>
  </div>
</template>

<script setup lang="ts">
import { useNow } from "@vueuse/core";
import { useSystemSettings } from "@/composables/useSystemSettings";
import { ref, watch, computed } from "vue";
import cronstrue from "cronstrue/i18n";
import { CronExpressionParser } from "cron-parser";

type CronInputProps = {
  modelValue?: string;
  allowManual?: boolean;
};

type CronParseResult = {
  valid: boolean;
  description: string;
  nextRuns: string[];
};

const props = withDefaults(defineProps<CronInputProps>(), {
  modelValue: "",
  allowManual: true,
});

const emit = defineEmits<{
  (event: "update:modelValue", value: string): void;
  (event: "update:description", value: string): void;
  (event: "update:valid", value: boolean): void;
}>();

const internalValue = ref(props.modelValue);
const { timezone } = useSystemSettings();
const now = useNow({ interval: 30_000 });

const presets = [
  { label: "每分钟", value: "* * * * *" },
  { label: "每小时", value: "0 * * * *" },
  { label: "每天 0:00", value: "0 0 * * *" },
  { label: "每天 8:00", value: "0 8 * * *" },
  { label: "每隔 5 分钟", value: "*/5 * * * *" },
  { label: "工作日 9:00", value: "0 9 * * 1-5" },
] as const;

const customEditor = ref(
  !!props.modelValue &&
    !presets.some((preset) => preset.value === props.modelValue),
);
const selectedPreset = computed(() =>
  customEditor.value
    ? "custom"
    : internalValue.value || (props.allowManual ? "" : undefined),
);
const selectPreset = (value: string) => {
  customEditor.value = value === "custom";
  if (!customEditor.value) {
    internalValue.value = value;
    handleInput(value);
  }
};

watch(
  () => props.modelValue,
  (newVal) => {
    internalValue.value = newVal;
    if (newVal && !presets.some((preset) => preset.value === newVal))
      customEditor.value = true;
  },
);

const handleInput = (val: string) => {
  emit("update:modelValue", val);
};

const parseResult = computed<CronParseResult>(() => {
  const val = internalValue.value?.trim();
  if (!val)
    return {
      valid: true,
      description: props.allowManual
        ? "手动执行"
        : "选择执行时间，或使用自定义 Cron。",
      nextRuns: [],
    };

  let description = "";
  let nextRuns: string[] = [];
  let valid = false;

  // 1. 尝试使用 cronstrue 进行翻译（它通常比 parser 更宽容）
  try {
    description = cronstrue.toString(val, {
      locale: "zh_CN",
      use24HourTimeFormat: true,
    });
    valid = true; // 翻译成功，初步认为有效
  } catch {
    return {
      valid: false,
      description: "无效的 Cron 表达式格式",
      nextRuns: [],
    };
  }

  // 2. 尝试获取下次运行时间
  try {
    const interval = CronExpressionParser.parse(val, {
      tz: timezone.value,
      currentDate: now.value,
    });
    for (let i = 0; i < 3; i++) {
      const date = interval.next().toDate();
      nextRuns.push(
        date.toLocaleString("zh-CN", {
          timeZone: timezone.value,
          month: "2-digit",
          day: "2-digit",
          hour: "2-digit",
          minute: "2-digit",
          second: val.split(/\s+/).length === 6 ? "2-digit" : undefined,
          hour12: false,
        }),
      );
    }
  } catch {
    return {
      valid: false,
      description: "无法计算执行时间，请检查 Cron 表达式",
      nextRuns: [],
    };
  }

  return { valid, description, nextRuns };
});

watch(
  parseResult,
  (res) => {
    emit("update:description", res.description);
    emit("update:valid", res.valid);
  },
  { immediate: true },
);
</script>

<style scoped>
.cron-input-container :deep(.el-input__wrapper) {
  box-shadow: none !important;
  border: 1px solid var(--el-border-color);
}
.cron-input-container :deep(.el-input__wrapper.is-focus) {
  border-color: var(--el-color-primary);
}
</style>
