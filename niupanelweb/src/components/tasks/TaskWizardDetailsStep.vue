<template>
  <div class="task-config-fields">
    <el-form
      ref="formRef"
      :model="form"
      :rules="rules"
      label-position="top"
      @submit.prevent
    >
      <el-form-item prop="name" label="任务名称"
        ><el-input
          v-model="form.name"
          aria-label="任务名称"
          placeholder="例如：每日签到脚本"
      /></el-form-item>
      <slot name="runtime" />
      <section class="task-plan-fields" :aria-labelledby="`${sectionId}-plan`">
        <h3 :id="`${sectionId}-plan`">执行方式</h3>
        <div
          class="segmented-tabs segmented-tabs--full"
          role="radiogroup"
          aria-label="执行方式"
        >
          <button
            v-for="mode in scheduleOptions"
            :key="mode.value"
            type="button"
            role="radio"
            :aria-checked="scheduleMode === mode.value"
            class="segmented-tabs__item"
            :class="{ 'is-active': scheduleMode === mode.value }"
            @click="selectSchedule(mode.value)"
          >
            {{ mode.label }}
          </button>
        </div>
        <div v-if="scheduleMode === 'cron'" class="task-cron-field">
          <CronInput
            v-model="form.cron_schedule"
            :allow-manual="false"
            @update:description="emit('update:cronDescription', $event)"
            @update:valid="emit('update:cronValid', $event)"
          />
          <p v-if="missingCron" role="alert" class="task-plan-error">
            请输入定时表达式，或选择手动执行。
          </p>
        </div>
        <div v-else-if="scheduleMode === 'random'" class="task-random-fields">
          <label
            ><span>起始时间</span
            ><el-time-picker
              v-model="form.random_config.start"
              aria-label="起始时间"
              format="HH:mm"
              value-format="HH:mm"
              placeholder="起始时间"
              class="!w-full"
          /></label>
          <label
            ><span>截止时间</span
            ><el-time-picker
              v-model="form.random_config.end"
              aria-label="截止时间"
              format="HH:mm"
              value-format="HH:mm"
              placeholder="截止时间"
              class="!w-full"
          /></label>
          <label
            ><span>运行次数</span
            ><el-input-number
              v-model="form.random_config.count"
              aria-label="运行次数"
              :min="1"
              :max="100"
              class="!w-full"
              controls-position="right"
          /></label>
        </div>
      </section>
      <details
        class="task-extra-fields"
        :open="extraOpen"
        @toggle="extraOpen = ($event.target as HTMLDetailsElement).open"
      >
        <summary>
          更多选项<span class="task-extra-hint"
            ><span class="i-ep-arrow-down" aria-hidden="true"></span
          ></span>
        </summary>
        <div class="task-extra-content">
          <el-form-item label="任务描述"
            ><el-input
              v-model="form.description"
              aria-label="任务描述"
              type="textarea"
              :rows="2"
              placeholder="补充任务用途或说明"
          /></el-form-item>
          <div class="task-notify-setting">
            <label :for="`${sectionId}-notify`">运行结束通知</label
            ><el-switch
              :id="`${sectionId}-notify`"
              v-model="form.notify"
              aria-label="运行结束通知"
            />
          </div>
          <el-form-item label="后续任务"
            ><el-select
              v-model="form.trigger_next_tasks"
              aria-label="后续任务"
              placeholder="成功后自动触发（可选）"
              class="w-full"
              multiple
              filterable
              collapse-tags
              collapse-tags-tooltip
              ><el-option
                v-for="item in allTasks"
                :key="item.id"
                :label="item.name"
                :value="item.id"
                :disabled="item.id === initialTaskId" /></el-select
          ></el-form-item>
        </div>
      </details>
    </el-form>
  </div>
</template>
<script setup lang="ts">
import { computed, ref, useId, watch } from "vue";
import type { FormInstance } from "element-plus";
import type { TaskWizardForm } from "../../composables/taskWizardHelpers";
import CronInput from "../common/CronInput.vue";
type ScheduleMode = "manual" | "cron" | "random";
const scheduleOptions: { value: ScheduleMode; label: string }[] = [
  { value: "manual", label: "手动执行" },
  { value: "cron", label: "定时执行" },
  { value: "random", label: "随机执行" },
];
const props = defineProps<{
  allTasks: { id: number; name: string }[];
  cronDescription: string;
  cronValid: boolean;
  form: TaskWizardForm;
  initialTaskId?: number;
}>();
const emit = defineEmits<{
  (event: "update:cronDescription", value: string): void;
  (event: "update:cronValid", value: boolean): void;
}>();
const sectionId = useId();
const formRef = ref<FormInstance | null>(null);
const scheduleMode = ref<ScheduleMode>(
  props.form.enableRandom
    ? "random"
    : props.form.cron_schedule
      ? "cron"
      : "manual",
);
const retainedCron = ref(props.form.cron_schedule);
const missingCron = ref(false);
const extraOpen = ref(false);
const hasExtra = computed(() =>
  Boolean(
    props.form.description ||
      props.form.notify ||
      props.form.trigger_next_tasks?.length,
  ),
);
watch(
  hasExtra,
  (configured) => {
    if (configured) extraOpen.value = true;
  },
  { immediate: true },
);
watch(
  () => [props.form.enableRandom, props.form.cron_schedule] as const,
  ([random, cron]) => {
    if (random) scheduleMode.value = "random";
    else if (cron) {
      scheduleMode.value = "cron";
      retainedCron.value = cron;
    }
    if (cron) missingCron.value = false;
  },
);
const selectSchedule = (mode: unknown) => {
  if (mode !== "manual" && mode !== "cron" && mode !== "random") return;
  if (props.form.cron_schedule) retainedCron.value = props.form.cron_schedule;
  scheduleMode.value = mode;
  missingCron.value = false;
  props.form.enableRandom = mode === "random";
  props.form.cron_schedule = mode === "cron" ? retainedCron.value : "";
};
const rules = {
  name: [
    {
      required: true,
      whitespace: true,
      message: "请输入任务名称",
      trigger: "blur",
    },
  ],
};
const validate = async () => {
  if (!formRef.value) return false;
  const valid = await new Promise<boolean>((resolve) =>
    formRef.value!.validate((result) => resolve(result)),
  );
  missingCron.value =
    scheduleMode.value === "cron" && !props.form.cron_schedule.trim();
  return valid && !missingCron.value;
};
defineExpose({ validate });
</script>
<style scoped>
.task-config-fields {
  container-type: inline-size;
}
.task-plan-fields {
  margin-top: 16px;
}
.task-plan-fields h3 {
  margin: 0 0 8px;
  font-size: 13px;
  font-weight: 600;
  color: var(--text-default);
}
.task-plan-fields :deep(.el-radio) {
  min-height: 40px;
  margin-right: 18px;
}
.task-plan-fields :deep(.el-radio__label) {
  font-size: 12px;
}
.task-plan-note {
  margin: 4px 0 0;
  font-size: 12px;
  line-height: 1.7;
  color: var(--text-secondary);
}
.task-cron-field {
  padding-top: 12px;
}
.task-plan-error {
  margin-top: 8px;
  font-size: 12px;
  color: var(--danger-subtle-text);
}
.task-random-fields {
  display: grid;
  grid-template-columns: repeat(3, minmax(0, 1fr));
  gap: 10px;
  padding-top: 12px;
}
.task-random-fields label {
  display: block;
  min-width: 0;
}
.task-random-fields label > span {
  display: block;
  margin-bottom: 6px;
  font-size: 12px;
  color: var(--text-secondary);
}
.task-extra-fields {
  margin-top: 16px;
  border-top: 1px solid var(--border-light);
  padding-top: 8px;
}
.task-extra-fields summary {
  display: flex;
  align-items: center;
  justify-content: space-between;
  min-height: 36px;
  cursor: pointer;
  font-size: 13px;
  font-weight: 500;
  color: var(--text-default);
}
.task-extra-fields summary > .task-extra-hint {
  color: var(--text-muted);
  font-size: 11px;
  font-weight: 400;
}
.task-extra-content {
  padding-top: 16px;
}
.task-notify-setting {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 12px;
  min-height: 44px;
  margin-bottom: 16px;
  font-size: 13px;
  color: var(--text-secondary);
}
@container (max-width:420px) {
  .task-extra-fields summary {
    min-height: 44px;
  }
  .task-random-fields {
    grid-template-columns: 1fr;
  }
  .task-plan-fields :deep(.el-radio) {
    min-height: 44px;
    margin-right: 12px;
  }
}
.task-extra-hint {
  display: inline-flex;
  align-items: center;
  gap: 8px;
}
.task-extra-hint > span {
  font-size: 12px;
  transition: transform 0.16s ease-out;
}
.task-extra-fields[open] .task-extra-hint > span {
  transform: rotate(180deg);
}
</style>
