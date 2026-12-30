<template>
  <ResponsiveDialog
    v-model:visible="visibleValue"
    :title="editingId ? '编辑变量' : '新建变量'"
    desktop-size="sm"
    content-preset="form"
    mobile-mode="fullscreen"
    append-to-body
    destroy-on-close
  >
    <div class="flex flex-1 flex-col gap-4">
      <el-form ref="formRef" :model="form" label-position="top" :rules="rules">
        <el-form-item v-if="activeTab === 'Script'" prop="scope_ids">
          <template #label>
            <span class="label-xs">关联任务</span>
          </template>
          <el-select
            v-model="form.scope_ids"
            aria-label="关联任务"
            placeholder="选择关联任务"
            class="w-full variable-task-select"
            filterable
            multiple
            collapse-tags
            collapse-tags-tooltip
          >
            <el-option
              v-for="item in tasks"
              :key="item.id"
              :label="item.name"
              :value="item.id"
            >
              <div class="variable-task-option">
                <span class="variable-task-option__name">{{ item.name }}</span>
                <span class="variable-task-option__id">#{{ item.id }}</span>
              </div>
            </el-option>
          </el-select>
        </el-form-item>

        <el-form-item prop="key">
          <template #label>
            <span class="label-xs">变量键名</span>
          </template>
          <el-input
            v-model="form.key"
            aria-label="变量键名"
            :maxlength="128"
            autocomplete="off"
            placeholder="例如: API_ENDPOINT"
            class="modern-input font-mono !text-xs"
          />
        </el-form-item>

        <el-form-item prop="value">
          <template #label>
            <span class="label-xs">变量取值</span>
          </template>
          <el-input
            v-model="form.value"
            aria-label="变量取值"
            type="textarea"
            :maxlength="1048576"
            :rows="isMobile ? 6 : 6"
            :autosize="{
              minRows: isMobile ? 6 : 5,
              maxRows: isMobile ? 12 : 12,
            }"
            placeholder="在此输入 Token、路径或配置值"
            class="modern-input font-mono !text-xs"
          />
        </el-form-item>

        <el-form-item prop="remarks">
          <template #label>
            <span class="label-xs">备注说明</span>
          </template>
          <el-input
            v-model="form.remarks"
            aria-label="备注说明"
            :maxlength="2000"
            placeholder="简要说明此变量用途"
            class="modern-input"
          />
        </el-form-item>

        <div
          class="flex items-center justify-between rounded-md border border-light bg-subtle px-3 py-2.5"
        >
          <span class="text-[13px] font-semibold text-default">启用变量</span>
          <el-switch v-model="form.enabled" aria-label="启用变量" />
        </div>
      </el-form>
    </div>

    <template #footer>
      <el-button :disabled="submitting" @click="visibleValue = false"
        >取消</el-button
      >
      <el-button
        type="primary"
        :loading="submitting"
        :disabled="submitting"
        @click="submit"
      >
        {{ submitting ? "保存中…" : editingId ? "保存" : "创建" }}
      </el-button>
    </template>
  </ResponsiveDialog>
</template>

<script setup lang="ts">
import { computed, ref } from "vue";
import type { FormInstance, FormRules } from "element-plus";
import type { VariableFormState } from "../../composables/useVariableForm";
import ResponsiveDialog from "../common/ResponsiveDialog.vue";

type VariableFormTask = {
  id: number;
  name: string;
};

const props = defineProps<{
  activeTab: string;
  editingId: number | null;
  form: VariableFormState;
  isMobile: boolean;
  rules: FormRules;
  submitting: boolean;
  tasks: VariableFormTask[];
  visible: boolean;
}>();

const emit = defineEmits<{
  (event: "submit"): void;
  (event: "update:visible", visible: boolean): void;
}>();

const formRef = ref<FormInstance | null>(null);

const visibleValue = computed({
  get: () => props.visible,
  set: (visible: boolean) => emit("update:visible", visible),
});

const submit = async () => {
  if (!formRef.value) return;

  const valid = await formRef.value.validate().catch(() => false);
  if (!valid) return;

  emit("submit");
};
</script>

<style scoped>
.variable-task-select :deep(.el-select__wrapper) {
  min-height: 36px;
}
.variable-task-select :deep(.el-tag) {
  height: 22px;
  padding: 0 7px;
  border: 1px solid var(--border-light);
  background: var(--bg-subtle);
  color: var(--text-default);
  font-size: 12px;
}
.variable-task-select :deep(.el-tag .el-tag__close) {
  color: var(--text-muted);
}
.variable-task-select :deep(.el-tag .el-tag__close:hover) {
  background: var(--border-light);
  color: var(--text-default);
}
.variable-task-option {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 12px;
  width: 100%;
  min-width: 0;
  padding-right: 18px;
}
.variable-task-option__name {
  min-width: 0;
  overflow: hidden;
  text-overflow: ellipsis;
  white-space: nowrap;
  font-size: 13px;
  font-weight: 500;
}
.variable-task-option__id {
  flex-shrink: 0;
  color: var(--text-muted);
  font-family: var(--font-mono);
  font-size: 11px;
  font-variant-numeric: tabular-nums;
}
</style>
