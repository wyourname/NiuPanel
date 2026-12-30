import type { CreateTaskRequest, Task } from "@/types";
import { ref, type ComputedRef, type Ref } from "vue";
import { ElMessage } from "element-plus";
import { isAxiosError } from "axios";
import * as fileApi from "../api/file_manager";
import * as taskApi from "../api/tasks";
import { createUploadFormData } from "../api/upload";
import {
  resolveUploadDirectory,
  type TaskVariableItem,
  type TaskWizardForm,
  type TaskWizardScriptSourceMode,
} from "./taskWizardHelpers";
import type { TaskWizardInitialData } from "./useTaskWizardData";

type UseTaskWizardSubmitOptions = {
  form: TaskWizardForm;
  getSubmitVariables: () => TaskVariableItem[];
  initialData: ComputedRef<TaskWizardInitialData | undefined>;
  isEdit: ComputedRef<boolean>;
  onSuccess: (task: Task) => void;
  scriptSourceMode: Ref<TaskWizardScriptSourceMode>;
  uploadedFile: Ref<File | null>;
  scriptUrl: Ref<string>;
};

export function useTaskWizardSubmit({
  form,
  getSubmitVariables,
  initialData,
  isEdit,
  onSuccess,
  scriptSourceMode,
  uploadedFile,
  scriptUrl,
}: UseTaskWizardSubmitOptions) {
  const submitting = ref(false);
  const submitError = ref("");

  const uploadScriptIfNeeded = async () => {
    if (scriptSourceMode.value !== "upload" || !uploadedFile.value) {
      return;
    }

    const formData = createUploadFormData([["file", uploadedFile.value]]);

    const dir = resolveUploadDirectory(
      uploadedFile.value.name,
      isEdit.value ? initialData.value?.path : undefined,
    );

    await fileApi.uploadFile(dir, formData);
    form.path = `${dir}/${uploadedFile.value.name}`;
    form.command = "";
  };

  const buildPayload = (): CreateTaskRequest => {
    const { enableRandom, random_config, ...settings } = form;
    const payload: CreateTaskRequest = {
      ...settings,
      variables: getSubmitVariables(),
      cron_schedule: enableRandom ? "" : form.cron_schedule,
      random_config: enableRandom ? random_config : null,
    };

    if (scriptSourceMode.value === "command") {
      payload.path = "";
    } else {
      payload.command = "";
      if (scriptSourceMode.value === "url") payload.path = "";
    }

    return payload;
  };

  const submit = async () => {
    if (submitting.value) return;
    submitting.value = true;
    submitError.value = "";

    try {
      await uploadScriptIfNeeded();

      const payload = buildPayload();
      const data = initialData.value;

      const response =
        isEdit.value && data?.id
          ? await taskApi.updateTask(data.id, payload)
          : scriptSourceMode.value === "url"
            ? await taskApi.quickCreateFromUrl(scriptUrl.value.trim(), payload)
            : await taskApi.createTask(payload);
      ElMessage.success(isEdit.value ? "任务已保存" : "任务已创建");
      onSuccess(response.data);
    } catch (error) {
      const reason = isAxiosError<{ message?: string }>(error)
        ? error.response?.data?.message
        : undefined;
      submitError.value = reason
        ? `${reason}。配置已保留，可修改后重试。`
        : "保存失败，配置已保留，请检查后重试。";
      console.error(error);
    } finally {
      submitting.value = false;
    }
  };

  return {
    submit,
    submitting,
    submitError,
  };
}
