<template>
  <div class="task-config-fields">
    <el-form
      ref="formRef"
      :model="form"
      :rules="rules"
      label-position="top"
      @submit.prevent
    >
      <el-form-item prop="name" label="任务名称">
        <el-input
          v-model="form.name"
          aria-label="任务名称"
          placeholder="例如：每日签到脚本"
        />
      </el-form-item>

      <section class="task-plan-fields" :aria-labelledby="`${sectionId}-plan`">
        <h3 :id="`${sectionId}-plan`" class="composer-field-label">执行方式</h3>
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
            class="segmented-tabs__item cursor-pointer"
            :class="{ 'is-active': scheduleMode === mode.value }"
            @click="selectSchedule(mode.value)"
          >
            {{ mode.label }}
          </button>
        </div>

        <p
          v-if="scheduleMode === 'manual'"
          class="task-plan-note rounded-md border border-light bg-subtle/60 px-3.5 py-2.5 text-xs leading-relaxed text-secondary"
        >
          创建后不会自动调度，可在任务列表中随时手动运行。
        </p>

        <div v-else-if="scheduleMode === 'cron'" class="task-cron-field">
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
          <label>
            <span class="composer-field-label">起始时间</span>
            <el-time-picker
              v-model="form.random_config.start"
              aria-label="起始时间"
              format="HH:mm"
              value-format="HH:mm"
              placeholder="起始时间"
              class="!w-full"
            />
          </label>
          <label>
            <span class="composer-field-label">截止时间</span>
            <el-time-picker
              v-model="form.random_config.end"
              aria-label="截止时间"
              format="HH:mm"
              value-format="HH:mm"
              placeholder="截止时间"
              class="!w-full"
            />
          </label>
          <label>
            <span class="composer-field-label">运行次数</span>
            <el-input-number
              v-model="form.random_config.count"
              aria-label="运行次数"
              :min="1"
              :max="100"
              class="!w-full"
              controls-position="right"
            />
          </label>
        </div>
      </section>
    </el-form>
  </div>
</template>

<script setup lang="ts">
import { ref, useId, watch } from "vue";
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
  cronDescription: string;
  cronValid: boolean;
  form: TaskWizardForm;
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
.composer-field-label {
  display: block;
  margin: 0 0 6px;
  font-size: 12px;
  font-weight: 600;
  line-height: 1.4;
  color: var(--text-secondary);
}
.task-plan-fields {
  margin-top: 16px;
}
.task-plan-note {
  margin: 12px 0 0;
}
.task-cron-field {
  padding-top: 12px;
}
.task-plan-error {
  margin: 8px 0 0;
  font-size: 12px;
  color: var(--danger-subtle-text);
}
.task-random-fields {
  display: grid;
  grid-template-columns: repeat(3, minmax(0, 1fr));
  gap: 12px;
  padding-top: 12px;
}
.task-random-fields label {
  display: block;
  min-width: 0;
}
@container (max-width: 420px) {
  .task-random-fields {
    grid-template-columns: 1fr;
  }
}
</style>
