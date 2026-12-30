<template>
  <div
    class="task-wizard task-composer"
    :aria-busy="initializing || validating || submitting"
  >
    <div
      class="task-wizard-content task-composer-content custom-scrollbar"
      v-loading="initializing"
    >
      <section
        ref="sourcePane"
        class="task-composer-source custom-scrollbar"
        :aria-labelledby="`${composerId}-source`"
      >
        <header class="composer-section-heading">
          <h2 :id="`${composerId}-source`">脚本来源</h2>
        </header>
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
      </section>
      <section
        ref="configPane"
        class="task-composer-config custom-scrollbar"
        :aria-labelledby="`${composerId}-config`"
      >
        <header class="composer-section-heading">
          <h2 :id="`${composerId}-config`">运行配置</h2>
        </header>
        <TaskWizardDetailsStep
          ref="detailsStepRef"
          v-model:cron-description="cronDescription"
          v-model:cron-valid="cronValid"
          :all-tasks="allTasks"
          :form="form"
          :initial-task-id="props.initialData?.id"
        >
          <template #runtime>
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
          </template>
        </TaskWizardDetailsStep>
        <TaskWizardEnvironmentStep
          section="options"
          v-model:variable-mode="variableMode"
          v-model:variables-bulk="variablesBulk"
          :form="form"
          :node-versions="nodeVersions"
          :python-versions="pythonVersions"
          :variables-list="variablesList"
        />
      </section>
    </div>
    <footer class="task-composer-footer">
      <p
        v-if="submitError"
        class="task-composer-hint composer-source-error"
        role="alert"
      >
        {{ submitError }}
      </p>
      <div class="task-composer-buttons ml-auto">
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
  display: grid;
  grid-template-columns: minmax(0, 1.05fr) minmax(0, 1fr);
  flex: 1;
  min-height: 0;
  min-width: 0;
  overflow: hidden;
}
.task-composer-source,
.task-composer-config {
  min-height: 0;
  min-width: 0;
  overflow-x: hidden;
  overflow-y: auto;
  padding: 24px;
}
.task-composer-source {
  background: var(--bg-subtle);
  border-right: 1px solid var(--border-light);
}
.task-composer-config {
  background: var(--bg-card);
}
.composer-section-heading {
  margin: 0 0 22px;
}
.composer-section-heading h2 {
  margin: 0;
  font-size: 16px;
  font-weight: 650;
  color: var(--text-default);
}
.composer-section-heading p {
  margin: 8px 0 0;
  font-size: 12px;
  line-height: 1.7;
  color: var(--text-secondary);
}
.composer-source-error {
  margin: 16px 0 0;
  padding: 10px 12px;
  border-radius: 7px;
  background: var(--danger-subtle-bg);
  color: var(--danger-subtle-text);
  font-size: 13px;
}
.task-composer-footer {
  display: flex;
  align-items: center;
  justify-content: space-between;
  flex-shrink: 0;
  gap: 16px;
  min-height: 72px;
  padding: 14px 20px;
  border-top: 1px solid var(--border-light);
  background: var(--bg-card);
}
.task-composer-hint {
  margin: 0;
  min-width: 0;
  color: var(--text-secondary);
  font-size: 12px;
  line-height: 1.6;
}
.task-composer-buttons {
  display: flex;
  flex-shrink: 0;
  align-items: center;
  gap: 10px;
}
.task-composer :deep(.toolbar-button) {
  min-height: 44px;
}
.task-composer-content :deep(.el-input__wrapper),
.task-composer-content :deep(.el-select__wrapper) {
  min-height: 40px;
}
.task-composer-content :deep(.el-form-item__label) {
  font-weight: 600;
  font-size: 13px;
}
@container (max-width:860px) {
  .task-composer-content {
    display: block;
    overflow-x: hidden;
    overflow-y: auto;
  }
  .task-composer-source,
  .task-composer-config {
    overflow: visible;
    padding: 20px;
  }
  .task-composer-source {
    border-right: 0;
    border-bottom: 1px solid var(--border-light);
  }
  .task-composer-footer {
    flex-wrap: wrap;
    gap: 8px;
    padding: 12px 16px;
  }
  .task-composer-hint {
    flex: 1 1 100%;
    font-size: 11px;
  }
  .task-composer-buttons {
    justify-content: flex-end;
    width: 100%;
  }
  .task-composer-content :deep(.el-input__wrapper),
  .task-composer-content :deep(.el-select__wrapper) {
    min-height: 44px;
  }
}
</style>
