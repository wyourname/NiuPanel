<template>
  <div
    class="task-wizard task-composer"
    :aria-busy="initializing || validating || submitting"
  >
    <div
      class="task-wizard-content task-composer-content custom-scrollbar"
      v-loading="initializing"
    >
      <div class="task-composer-grid">
        <div ref="sourcePane" class="task-composer-column">
          <section
            class="composer-card"
            :aria-labelledby="`${composerId}-source`"
          >
            <header class="composer-card__header">
              <div class="composer-card__title">
                <span class="i-ep-document composer-card__icon" aria-hidden="true"></span>
                <h2 :id="`${composerId}-source`">脚本来源</h2>
              </div>
              <span class="composer-card__meta truncate" :title="sourceBadge">
                {{ sourceBadge }}
              </span>
            </header>
            <div class="composer-card__body">
              <TaskWizardScriptStep
                v-model:script-url="scriptUrl"
                :allow-url="!isEdit"
                :url-error="sourceError"
                v-model:command="form.command"
                v-model:path="form.path"
                v-model:script-source-mode="scriptSourceMode"
                v-model:search-query="searchQuery"
                :browser-items="browserItems"
                :browser-loading="browserLoading"
                :current-path="currentPath"
                :path-parts="pathParts"
                :uploaded-file="uploadedFile"
                @browser-item-click="handleBrowserItemClick"
                @clear-uploaded-file="uploadedFile = null"
                @navigate="navigate"
                @navigate-up="navigateUp"
                @script-upload="handleScriptUpload"
              />
              <p
                v-if="sourceError && scriptSourceMode !== 'url'"
                class="composer-source-error"
                role="alert"
              >
                {{ sourceError }}
              </p>
            </div>
          </section>

          <section
            class="composer-card"
            :aria-labelledby="`${composerId}-runtime`"
          >
            <header class="composer-card__header">
              <div class="composer-card__title">
                <span class="i-ep-cpu composer-card__icon" aria-hidden="true"></span>
                <h2 :id="`${composerId}-runtime`">运行环境</h2>
              </div>
              <span class="composer-card__meta truncate" :title="runtimeLabel">
                {{ runtimeLabel }}
              </span>
            </header>
            <div class="composer-card__body">
              <TaskWizardEnvironmentStep
                section="runtime"
                v-model:variable-mode="variableMode"
                v-model:variables-bulk="variablesBulk"
                :form="form"
                :node-versions="nodeVersions"
                :python-versions="pythonVersions"
                :variables-list="variablesList"
                @environment-installed="refreshEnvironments"
                @runtime-busy="runtimeInstalling = $event"
              />
            </div>
          </section>
        </div>

        <div ref="configPane" class="task-composer-column">
          <section
            class="composer-card"
            :aria-labelledby="`${composerId}-details`"
          >
            <header class="composer-card__header">
              <div class="composer-card__title">
                <span class="i-ep-calendar composer-card__icon" aria-hidden="true"></span>
                <h2 :id="`${composerId}-details`">任务与计划</h2>
              </div>
              <span class="composer-card__meta">{{ scheduleLabel }}</span>
            </header>
            <div class="composer-card__body">
              <TaskWizardDetailsStep
                ref="detailsStepRef"
                v-model:cron-description="cronDescription"
                v-model:cron-valid="cronValid"
                :form="form"
              />
            </div>
          </section>

          <section
            class="composer-card"
            :aria-labelledby="`${composerId}-options`"
          >
            <header class="composer-card__header">
              <div class="composer-card__title">
                <span class="i-ep-operation composer-card__icon" aria-hidden="true"></span>
                <h2 :id="`${composerId}-options`">高级配置</h2>
              </div>
              <span class="composer-card__meta">可选</span>
            </header>
            <div class="composer-card__body composer-card__body--flush">
              <TaskWizardEnvironmentStep
                section="options"
                v-model:variable-mode="variableMode"
                v-model:variables-bulk="variablesBulk"
                :all-tasks="allTasks"
                :form="form"
                :initial-task-id="props.initialData?.id"
                :node-versions="nodeVersions"
                :python-versions="pythonVersions"
                :variables-list="variablesList"
              />
            </div>
          </section>
        </div>
      </div>
    </div>

    <footer class="task-composer-footer">
      <p
        v-if="submitError"
        class="task-composer-hint composer-source-error"
        role="alert"
      >
        {{ submitError }}
      </p>
      <div v-else class="task-composer-summary">
        <span class="task-composer-summary__text truncate">{{
          footerSummary
        }}</span>
        <span v-if="dirty" class="task-composer-dirty">未保存</span>
      </div>
      <div class="task-composer-buttons">
        <ToolbarButton
          :disabled="submitting || validating"
          variant="soft"
          @click="emit('cancel')"
          >取消</ToolbarButton
        ><ToolbarButton
          variant="primary"
          :disabled="
            initializing || submitting || validating || runtimeInstalling
          "
          @click="handleSubmit"
          ><template #icon><span class="i-ep-check"></span></template
          >{{
            submitting
              ? scriptSourceMode === "url"
                ? "下载并创建中…"
                : "保存中…"
              : isEdit
                ? "保存修改"
                : "创建任务"
          }}</ToolbarButton
        >
      </div>
    </footer>
  </div>
</template>

<script setup lang="ts">
import {
  computed,
  onMounted,
  onUnmounted,
  reactive,
  ref,
  useId,
  watch,
} from "vue";
import { ElMessage, ElMessageBox } from "element-plus";
import {
  createTaskWizardForm,
  getTaskScriptUrl,
  inferScriptEnvironment,
  validateTaskScriptUrl,
  type TaskWizardScriptSourceMode,
} from "../../composables/taskWizardHelpers";
import {
  useTaskWizardData,
  type TaskWizardInitialData,
} from "../../composables/useTaskWizardData";
import { useTaskWizardFileBrowser } from "../../composables/useTaskWizardFileBrowser";
import { useTaskWizardSubmit } from "../../composables/useTaskWizardSubmit";
import { useTaskWizardVariables } from "../../composables/useTaskWizardVariables";
import TaskWizardDetailsStep from "./TaskWizardDetailsStep.vue";
import TaskWizardEnvironmentStep from "./TaskWizardEnvironmentStep.vue";
import TaskWizardScriptStep from "./TaskWizardScriptStep.vue";
import ToolbarButton from "../common/ToolbarButton.vue";

type TaskWizardDetailsStepExpose = {
  validate: () => Promise<boolean>;
};

const props = defineProps<{
  initialData?: TaskWizardInitialData;
  sourceRequest?: { mode: TaskWizardScriptSourceMode };
}>();

const emit = defineEmits<{
  (e: "success"): void;
  (e: "cancel"): void;
}>();

const composerId = useId();
const initialData = computed(() => props.initialData);

// State

const initializing = ref(true);
const runtimeInstalling = ref(false);
const validating = ref(false);
const sourceError = ref("");
const sourcePane = ref<HTMLElement | null>(null);
const configPane = ref<HTMLElement | null>(null);
const sourceRuntime = new Map<
  TaskWizardScriptSourceMode,
  { env_type: string; env_version: string }
>();

const cronDescription = ref("");
const cronValid = ref(true);

const scriptSourceMode = ref<TaskWizardScriptSourceMode>("upload");
const scriptUrl = ref("");

const isEdit = computed(() => !!initialData.value?.id);

// Form Data

const form = reactive(createTaskWizardForm());
watch(
  () => form.env_type,
  () => {
    runtimeInstalling.value = false;
  },
);

const detailsStepRef = ref<TaskWizardDetailsStepExpose | null>(null);

const {
  getSubmitVariables,
  setVariables,
  variableMode,
  variablesBulk,
  variablesList,
} = useTaskWizardVariables();

const {
  allTasks,
  loadWizardData,
  refreshEnvironments,
  nodeVersions,
  pythonVersions,
} = useTaskWizardData({
  form,
  initialData,
  isEdit,
  scriptSourceMode,
  setVariables,
});

const {
  applyUploadedFile,
  browserItems,
  browserLoading,
  currentPath,
  handleBrowserItemClick,
  handleScriptUpload,
  navigate,
  navigateUp,
  pathParts,
  searchQuery,
  uploadedFile,
} = useTaskWizardFileBrowser({
  form,
  isEdit,
  nodeVersions,
  pythonVersions,
});

const { submit, submitting, submitError } = useTaskWizardSubmit({
  form,
  getSubmitVariables,
  initialData,
  isEdit,
  onSuccess: () => {
    initialSnapshot.value = snapshot();
    emit("success");
  },
  scriptSourceMode,
  uploadedFile,
  scriptUrl,
});

const initialSnapshot = ref("");
const snapshot = () =>
  JSON.stringify({
    form,
    variables: getSubmitVariables(),
    source: scriptSourceMode.value,
    url: scriptUrl.value,
    upload: uploadedFile.value?.name,
  });
const dirty = computed(
  () => !initializing.value && initialSnapshot.value !== snapshot(),
);
const confirmClose = async () => {
  if (submitting.value || validating.value) return false;
  if (!dirty.value) return true;
  try {
    await ElMessageBox.confirm("放弃未保存的任务配置？", "关闭任务配置", {
      confirmButtonText: "放弃修改",
      cancelButtonText: "继续编辑",
      type: "warning",
    });
    return true;
  } catch {
    return false;
  }
};
const beforeUnload = (event: BeforeUnloadEvent) => {
  if (dirty.value) event.preventDefault();
};
onMounted(() => window.addEventListener("beforeunload", beforeUnload));
onUnmounted(() => window.removeEventListener("beforeunload", beforeUnload));
defineExpose({ confirmClose });

const init = async () => {
  await loadWizardData();

  const initialUploadedFile = initialData.value?.uploadedFile;
  if (initialUploadedFile && !isEdit.value) {
    scriptSourceMode.value = "upload";
    applyUploadedFile(initialUploadedFile);
  }

  if (props.sourceRequest && !isEdit.value)
    scriptSourceMode.value = props.sourceRequest.mode;

  if (scriptSourceMode.value === "file") {
    await navigate("");
  }
  initializing.value = false;
  initialSnapshot.value = snapshot();
};

watch(
  () => props.sourceRequest,
  (request) => {
    if (request && !isEdit.value && !initializing.value)
      scriptSourceMode.value = request.mode;
  },
);
const urlFilename = computed(() => {
  if (validateTaskScriptUrl(scriptUrl.value)) return "";
  return getTaskScriptUrl(scriptUrl.value)?.filename || "";
});
const sourceModeLabels: Record<TaskWizardScriptSourceMode, string> = {
  upload: "上传脚本",
  url: "URL 导入",
  file: "选择文件",
  command: "输入命令",
};
const sourceBadge = computed(() => {
  if (scriptSourceMode.value === "upload" && uploadedFile.value) {
    return uploadedFile.value.name;
  }
  if (scriptSourceMode.value === "file" && form.path) {
    return form.path.split("/").pop() || form.path;
  }
  if (scriptSourceMode.value === "url" && urlFilename.value) {
    return urlFilename.value;
  }
  return sourceModeLabels[scriptSourceMode.value];
});
const runtimeLabel = computed(() => {
  if (form.env_type === "python") {
    return form.env_version ? `Python ${form.env_version}` : "Python";
  }
  if (form.env_type === "node") {
    return form.env_version ? `Node.js ${form.env_version}` : "Node.js";
  }
  return "Shell";
});
const scheduleLabel = computed(() => {
  if (form.enableRandom) return "随机执行";
  if (form.cron_schedule?.trim()) return "定时执行";
  return "手动执行";
});
const footerSummary = computed(
  () => `${runtimeLabel.value} · ${scheduleLabel.value}`,
);
let suggestedUrlName = "";
watch(urlFilename, (filename) => {
  if (!filename || scriptSourceMode.value !== "url") return;
  if (!form.name.trim() || form.name === suggestedUrlName) form.name = filename;
  suggestedUrlName = filename;
  Object.assign(
    form,
    inferScriptEnvironment(filename, pythonVersions.value, nodeVersions.value),
  );
});
watch(scriptSourceMode, (next, previous) => {
  sourceError.value = "";
  submitError.value = "";
  if (initializing.value) return;
  if (next === "file" && browserItems.value.length === 0) void navigate("");
  sourceRuntime.set(previous, {
    env_type: form.env_type,
    env_version: form.env_version,
  });
  const saved = sourceRuntime.get(next);
  if (saved) Object.assign(form, saved);
  else if (next === "url" && urlFilename.value)
    Object.assign(
      form,
      inferScriptEnvironment(
        urlFilename.value,
        pythonVersions.value,
        nodeVersions.value,
      ),
    );
  else if (next === "command" && !isEdit.value) {
    form.env_type = "sh";
    form.env_version = "";
  }
});
watch(
  () => [form.command, form.path, uploadedFile.value, scriptUrl.value],
  () => {
    sourceError.value = "";
  },
);

const validateScript = () => {
  sourceError.value =
    scriptSourceMode.value === "url"
      ? validateTaskScriptUrl(scriptUrl.value)
      : scriptSourceMode.value === "command" && !form.command.trim()
        ? "请输入要执行的命令。"
        : scriptSourceMode.value === "file" && !form.path
          ? "请选择一个脚本文件。"
          : scriptSourceMode.value === "upload" && !uploadedFile.value
            ? "请先上传一个脚本文件。"
            : "";
  return !sourceError.value;
};

const validateDetails = async () => {
  if (!(await detailsStepRef.value?.validate())) return false;
  if (!form.enableRandom && form.cron_schedule && !cronValid.value) {
    ElMessage.error("请修正定时表达式");
    return false;
  }
  if (
    form.enableRandom &&
    (!form.random_config.start ||
      !form.random_config.end ||
      form.random_config.start >= form.random_config.end)
  ) {
    ElMessage.error("随机执行的截止时间必须晚于起始时间");
    return false;
  }
  return true;
};

const handleSubmit = async () => {
  if (
    initializing.value ||
    submitting.value ||
    runtimeInstalling.value ||
    validating.value
  )
    return;
  validating.value = true;
  try {
    if (!validateScript()) {
      sourcePane.value?.scrollIntoView({ block: "start", behavior: "smooth" });
      return;
    }
    if (!(await validateDetails())) {
      configPane.value?.scrollIntoView({ block: "start", behavior: "smooth" });
      return;
    }
    await submit();
  } finally {
    validating.value = false;
  }
};

onMounted(init);
</script>

<style scoped>
.task-composer {
  display: flex;
  flex-direction: column;
  width: 100%;
  height: 100%;
  min-width: 0;
  min-height: 0;
  container-type: inline-size;
}
.task-composer-content {
  flex: 1;
  min-height: 0;
  min-width: 0;
  overflow-x: hidden;
  overflow-y: auto;
  padding: 20px;
  background: var(--bg-subtle);
}
.task-composer-grid {
  display: grid;
  grid-template-columns: repeat(2, minmax(0, 1fr));
  gap: 18px;
  align-items: start;
  width: 100%;
  max-width: 1120px;
  margin: 0 auto;
}
.task-composer-column {
  display: flex;
  flex-direction: column;
  gap: 18px;
  min-width: 0;
}
.composer-card {
  min-width: 0;
  overflow: hidden;
  border: 1px solid var(--border-light);
  border-radius: var(--radius-md);
  background: var(--bg-card);
}
.composer-card__header {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 12px;
  min-height: 46px;
  padding: 0 18px;
  border-bottom: 1px solid var(--border-light);
  background: var(--bg-card);
}
.composer-card__title {
  display: inline-flex;
  align-items: center;
  gap: 8px;
  min-width: 0;
  flex-shrink: 0;
}
.composer-card__title h2 {
  margin: 0;
  font-size: 14px;
  font-weight: 600;
  color: var(--text-default);
}
.composer-card__icon {
  flex-shrink: 0;
  font-size: 15px;
  color: var(--el-color-primary);
}
.composer-card__meta {
  max-width: 55%;
  padding: 2px 8px;
  border: 1px solid var(--border-light);
  border-radius: var(--radius-sm);
  background: var(--bg-subtle);
  color: var(--text-secondary);
  font-size: 11px;
  font-weight: 500;
  line-height: 1.5;
}
.composer-card__body {
  padding: 18px;
}
.composer-card__body--flush {
  padding: 0;
}
.composer-source-error {
  margin: 12px 0 0;
  padding: 10px 12px;
  border-radius: var(--radius-sm);
  background: var(--danger-subtle-bg);
  color: var(--danger-subtle-text);
  font-size: 12px;
  line-height: 1.5;
}
.task-composer-footer {
  display: flex;
  align-items: center;
  justify-content: space-between;
  flex-shrink: 0;
  gap: 16px;
  min-height: 64px;
  padding: 12px 20px;
  border-top: 1px solid var(--border-light);
  background: var(--bg-card);
}
.task-composer-summary {
  display: flex;
  align-items: center;
  gap: 8px;
  min-width: 0;
  color: var(--text-secondary);
  font-size: 12px;
}
.task-composer-summary__text {
  min-width: 0;
}
.task-composer-dirty {
  flex-shrink: 0;
  padding: 1px 7px;
  border: 1px solid var(--warning-subtle-border, var(--border-light));
  border-radius: var(--radius-sm);
  background: var(--warning-subtle-bg);
  color: var(--warning-subtle-text);
  font-size: 11px;
  font-weight: 500;
  line-height: 1.5;
}
.task-composer-hint {
  margin: 0;
  min-width: 0;
  font-size: 12px;
  line-height: 1.5;
}
.task-composer-buttons {
  display: flex;
  flex-shrink: 0;
  align-items: center;
  gap: 10px;
}
.task-composer :deep(.toolbar-button) {
  min-height: 38px;
}
.task-composer-content :deep(.el-input__wrapper),
.task-composer-content :deep(.el-select__wrapper),
.task-composer-content :deep(.runtime-static-field) {
  min-height: 40px;
}
.task-composer-content :deep(.el-form-item) {
  margin-bottom: 16px;
}
.task-composer-content :deep(.el-form-item:last-child) {
  margin-bottom: 0;
}
.task-composer-content :deep(.el-form-item__label) {
  font-size: 12px;
  font-weight: 600;
  color: var(--text-secondary);
  line-height: 1.4;
  padding-bottom: 6px;
}
.task-composer-content :deep(.segmented-tabs__item) {
  min-height: 34px;
}
@container (max-width: 840px) {
  .task-composer-content {
    padding: 16px;
  }
  .task-composer-grid {
    grid-template-columns: minmax(0, 1fr);
    gap: 16px;
  }
  .task-composer-column {
    gap: 16px;
  }
  .composer-card__header {
    padding: 0 16px;
  }
  .composer-card__body {
    padding: 16px;
  }
  .composer-card__body--flush {
    padding: 0;
  }
  .task-composer-footer {
    flex-wrap: wrap;
    gap: 10px;
    padding: 12px 16px;
  }
  .task-composer-summary,
  .task-composer-hint {
    flex: 1 1 100%;
    font-size: 12px;
  }
  .task-composer-buttons {
    justify-content: flex-end;
    width: 100%;
  }
  .task-composer :deep(.toolbar-button) {
    min-height: 44px;
  }
  .task-composer-content :deep(.el-input__wrapper),
  .task-composer-content :deep(.el-select__wrapper),
  .task-composer-content :deep(.runtime-static-field) {
    min-height: 44px;
  }
  .task-composer-content :deep(.segmented-tabs__item) {
    min-height: 38px;
  }
}
</style>
