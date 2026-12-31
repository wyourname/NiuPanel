<template>
  <div class="env-step flex min-w-0 flex-col">
    <section
      v-if="props.section === 'runtime' || props.section === 'all'"
      class="min-w-0 space-y-4"
      :class="{ 'border-b border-light pb-4': props.section === 'all' }"
    >
      <div class="runtime-grid">
        <label class="block min-w-0">
          <span class="composer-field-label">环境类型</span>
          <el-select
            v-model="form.env_type"
            @change="changeRuntime"
            aria-label="运行环境"
            class="w-full modern-input"
          >
            <el-option label="Python" value="python" />
            <el-option label="Node.js" value="node" />
            <el-option label="Shell" value="sh" />
          </el-select>
        </label>

        <label v-if="form.env_type === 'python'" class="block min-w-0">
          <span class="composer-field-label">环境版本</span>
          <el-select
            v-model="form.env_version"
            aria-label="环境版本"
            class="w-full modern-input"
            placeholder="默认版本"
          >
            <el-option
              v-for="version in pythonVersions"
              :key="version"
              :label="version"
              :value="version"
            />
          </el-select>
        </label>

        <label v-else-if="form.env_type === 'node'" class="block min-w-0">
          <span class="composer-field-label">环境版本</span>
          <el-select
            v-model="form.env_version"
            aria-label="环境版本"
            class="w-full modern-input"
            :placeholder="
              nodeVersions.length === 0 ? '无 Node 环境' : '选择环境'
            "
            :disabled="nodeVersions.length === 0"
          >
            <el-option
              v-for="version in nodeVersions"
              :key="version"
              :label="version"
              :value="version"
            />
          </el-select>
        </label>

        <div v-else class="block min-w-0">
          <span class="composer-field-label">环境版本</span>
          <div class="runtime-static-field" aria-live="polite">
            系统默认 (sh)
          </div>
        </div>
      </div>

      <TaskRuntimeSetup
        v-if="
          (form.env_type === 'python' && !pythonVersions.length) ||
          (form.env_type === 'node' && !nodeVersions.length)
        "
        :key="form.env_type"
        :env-type="form.env_type"
        @busy="emit('runtime-busy', $event)"
        @installed="
          (version) => {
            form.env_version = version;
            emit('environment-installed');
          }
        "
      />
    </section>

    <section
      v-if="props.section === 'options' || props.section === 'all'"
      class="composer-accordion-group min-w-0"
      aria-label="高级配置"
    >
      <details
        class="composer-accordion"
        :open="optionsOpen"
        @toggle="optionsOpen = ($event.target as HTMLDetailsElement).open"
      >
        <summary class="composer-accordion__summary">
          <span class="composer-accordion__title">
            <span
              class="i-ep-setting composer-accordion__icon"
              aria-hidden="true"
            ></span>
            <span class="truncate">依赖与环境变量</span>
            <span v-if="hasConfiguredOptions" class="composer-status-pill"
              >已配置</span
            >
          </span>
          <span
            class="details-chevron i-ep-arrow-down shrink-0 text-muted"
            aria-hidden="true"
          ></span>
        </summary>

        <div class="composer-accordion__body space-y-4">
          <label class="block min-w-0">
            <span class="composer-field-label">任务依赖</span>
            <el-input
              v-model="form.requirements"
              aria-label="任务依赖"
              type="textarea"
              :rows="3"
              :placeholder="
                form.env_type === 'node'
                  ? '依赖 (每行一个，如: axios)'
                  : '依赖包 (每行一个)'
              "
              class="w-full modern-input !text-xs"
            />
          </label>

          <div class="min-w-0 border-t border-light pt-4">
            <div
              class="mb-3 flex min-w-0 flex-wrap items-center justify-between gap-2"
            >
              <div class="min-w-0">
                <div class="composer-field-label !mb-0.5">环境变量</div>
                <p class="text-xs leading-4 text-muted">
                  运行时自动注入对应的 Key 和 Value。
                </p>
              </div>
              <div
                class="segmented-tabs shrink-0"
                role="group"
                aria-label="变量输入方式"
              >
                <button
                  type="button"
                  class="segmented-tabs__item cursor-pointer px-3"
                  :class="{ 'is-active': variableMode === 'bulk' }"
                  :aria-pressed="variableMode === 'bulk'"
                  @click="emit('update:variableMode', 'bulk')"
                >
                  批量
                </button>
                <button
                  type="button"
                  class="segmented-tabs__item cursor-pointer px-3"
                  :class="{ 'is-active': variableMode === 'list' }"
                  :aria-pressed="variableMode === 'list'"
                  @click="emit('update:variableMode', 'list')"
                >
                  列表
                </button>
              </div>
            </div>

            <div v-if="variableMode === 'bulk'" class="min-w-0">
              <el-input
                :model-value="variablesBulk"
                aria-label="环境变量"
                type="textarea"
                :rows="4"
                :placeholder="'KEY=VALUE\nAPI_TOKEN=...'"
                class="w-full modern-input font-mono !text-xs"
                @update:model-value="
                  emit('update:variablesBulk', String($event))
                "
              />
            </div>

            <div v-else class="min-w-0 space-y-2">
              <article
                v-for="(variable, index) in variablesList"
                :key="index"
                class="min-w-0 rounded-md border border-light bg-subtle/40 p-3"
              >
                <header class="mb-2 flex items-center justify-between gap-2">
                  <span class="font-mono text-xs font-semibold text-muted"
                    >变量 {{ index + 1 }}</span
                  >
                  <button
                    type="button"
                    class="flex h-7 w-7 shrink-0 cursor-pointer items-center justify-center rounded-md text-muted transition-colors hover:bg-rose-500/10 hover:text-rose-500"
                    title="删除变量"
                    aria-label="删除变量"
                    @click="variablesList.splice(index, 1)"
                  >
                    <div class="i-ep-delete text-sm" aria-hidden="true"></div>
                  </button>
                </header>
                <div class="variable-pair-grid">
                  <label class="block min-w-0">
                    <span class="composer-field-label">变量名</span>
                    <el-input
                      v-model="variable.key"
                      placeholder="例如 API_TOKEN"
                      class="w-full modern-input font-mono !text-xs"
                    />
                  </label>
                  <label class="block min-w-0">
                    <span class="composer-field-label">变量值</span>
                    <el-input
                      v-model="variable.value"
                      type="textarea"
                      :autosize="{ minRows: 1, maxRows: 4 }"
                      placeholder="输入变量值"
                      class="w-full modern-input font-mono !text-xs"
                    />
                  </label>
                </div>
              </article>

              <button
                type="button"
                class="flex min-h-[38px] w-full cursor-pointer items-center justify-center gap-1.5 rounded-md border border-dashed border-base px-3 py-2 text-xs font-semibold text-secondary transition-colors hover:border-primary/40 hover:bg-hover hover:text-primary"
                @click="variablesList.push({ key: '', value: '' })"
              >
                <span class="i-ep-plus text-sm" aria-hidden="true"></span>
                添加环境变量
              </button>
              <p class="text-center text-xs text-muted">
                已添加 {{ variablesList.length }} 项
              </p>
            </div>
          </div>
        </div>
      </details>

      <details
        class="composer-accordion"
        :open="resourcesOpen"
        @toggle="resourcesOpen = ($event.target as HTMLDetailsElement).open"
      >
        <summary class="composer-accordion__summary">
          <span class="composer-accordion__title">
            <span
              class="i-ep-odometer composer-accordion__icon"
              aria-hidden="true"
            ></span>
            <span class="truncate">资源限制</span>
            <span v-if="hasConfiguredResources" class="composer-status-pill"
              >已配置</span
            >
          </span>
          <span
            class="details-chevron i-ep-arrow-down shrink-0 text-muted"
            aria-hidden="true"
          ></span>
        </summary>

        <div class="composer-accordion__body space-y-3">
          <div class="resource-grid">
            <label class="block min-w-0">
              <span class="composer-field-label">CPU (%)</span>
              <el-input-number
                v-model="form.cpu_limit"
                aria-label="CPU 限制百分比"
                :min="0"
                :max="100"
                class="!w-full"
                controls-position="right"
              />
            </label>
            <label class="block min-w-0">
              <span class="composer-field-label">超时 (秒)</span>
              <el-input-number
                v-model="form.timeout_sec"
                aria-label="超时秒数"
                :min="0"
                class="!w-full"
                controls-position="right"
              />
            </label>
            <label class="block min-w-0">
              <span class="composer-field-label">内存 (MB)</span>
              <el-input-number
                v-model="form.memory_limit"
                aria-label="内存限制 MB"
                :min="0"
                class="!w-full"
                controls-position="right"
              />
            </label>
          </div>
          <p class="flex items-center gap-1.5 text-xs text-muted">
            <span class="i-ep-info-filled shrink-0" aria-hidden="true"></span>
            设置为 0 表示不限制资源配额。
          </p>
        </div>
      </details>

      <details
        class="composer-accordion"
        :open="extraOpen"
        @toggle="extraOpen = ($event.target as HTMLDetailsElement).open"
      >
        <summary class="composer-accordion__summary">
          <span class="composer-accordion__title">
            <span
              class="i-ep-bell composer-accordion__icon"
              aria-hidden="true"
            ></span>
            <span class="truncate">描述、通知与联动</span>
            <span v-if="hasConfiguredExtra" class="composer-status-pill"
              >已配置</span
            >
          </span>
          <span
            class="details-chevron i-ep-arrow-down shrink-0 text-muted"
            aria-hidden="true"
          ></span>
        </summary>

        <div class="composer-accordion__body space-y-4">
          <label class="block min-w-0">
            <span class="composer-field-label">任务描述</span>
            <el-input
              v-model="form.description"
              aria-label="任务描述"
              type="textarea"
              :rows="2"
              placeholder="补充任务用途或说明"
              class="w-full modern-input !text-xs"
            />
          </label>

          <div
            class="flex min-h-[40px] items-center justify-between gap-3 rounded-md border border-light bg-subtle/50 px-3 py-2"
          >
            <label
              :for="`${optionsId}-notify`"
              class="cursor-pointer text-xs font-semibold text-default"
              >运行结束通知</label
            >
            <el-switch
              :id="`${optionsId}-notify`"
              v-model="form.notify"
              aria-label="运行结束通知"
            />
          </div>

          <label class="block min-w-0">
            <span class="composer-field-label">后续任务</span>
            <el-select
              v-model="form.trigger_next_tasks"
              aria-label="后续任务"
              placeholder="成功后自动触发（可选）"
              class="w-full modern-input"
              multiple
              filterable
              collapse-tags
              collapse-tags-tooltip
            >
              <el-option
                v-for="item in props.allTasks"
                :key="item.id"
                :label="item.name"
                :value="item.id"
                :disabled="item.id === props.initialTaskId"
              />
            </el-select>
          </label>
        </div>
      </details>
    </section>
  </div>
</template>

<script setup lang="ts">
import { computed, ref, useId, watch } from "vue";
import TaskRuntimeSetup from "./TaskRuntimeSetup.vue";
import type {
  TaskVariableItem,
  TaskWizardForm,
} from "../../composables/taskWizardHelpers";

type TaskWizardVariableMode = "bulk" | "list";
type TaskWizardEnvironmentSection = "runtime" | "options" | "all";

const props = withDefaults(
  defineProps<{
    form: TaskWizardForm;
    nodeVersions: string[];
    pythonVersions: string[];
    variableMode: TaskWizardVariableMode;
    variablesBulk: string;
    variablesList: TaskVariableItem[];
    section?: TaskWizardEnvironmentSection;
    allTasks?: { id: number; name: string }[];
    initialTaskId?: number;
  }>(),
  { section: "all", allTasks: () => [] },
);

const optionsId = useId();

const hasConfiguredVariables = computed(() =>
  props.variableMode === "bulk"
    ? props.variablesBulk.trim().length > 0
    : props.variablesList.some(
        (variable) =>
          variable.key.trim().length > 0 || variable.value.trim().length > 0,
      ),
);

const hasConfiguredOptions = computed(
  () =>
    (props.form.requirements ?? "").trim().length > 0 ||
    hasConfiguredVariables.value,
);

const hasConfiguredResources = computed(
  () =>
    props.form.cpu_limit > 0 ||
    props.form.timeout_sec > 0 ||
    props.form.memory_limit > 0,
);

const hasConfiguredExtra = computed(() =>
  Boolean(
    props.form.description?.trim() ||
      props.form.notify ||
      props.form.trigger_next_tasks?.length,
  ),
);

const optionsOpen = ref(false);
const resourcesOpen = ref(false);
const extraOpen = ref(false);

watch(
  hasConfiguredOptions,
  (configured) => {
    if (configured) optionsOpen.value = true;
  },
  { immediate: true },
);
watch(
  hasConfiguredResources,
  (configured) => {
    if (configured) resourcesOpen.value = true;
  },
  { immediate: true },
);
watch(
  hasConfiguredExtra,
  (configured) => {
    if (configured) extraOpen.value = true;
  },
  { immediate: true },
);

const changeRuntime = (type: string) => {
  props.form.env_version =
    type === "python"
      ? props.pythonVersions[0] || ""
      : type === "node"
        ? props.nodeVersions[0] || ""
        : "";
};

const emit = defineEmits<{
  (event: "environment-installed"): void;
  (event: "runtime-busy", value: boolean): void;
  (event: "update:variableMode", value: TaskWizardVariableMode): void;
  (event: "update:variablesBulk", value: string): void;
}>();
</script>

<style scoped>
.env-step {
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
.runtime-grid {
  display: grid;
  grid-template-columns: repeat(2, minmax(0, 1fr));
  gap: 12px;
}
.runtime-static-field {
  display: flex;
  align-items: center;
  min-height: 40px;
  padding: 0 12px;
  border: 1px solid var(--border-light);
  border-radius: var(--radius-sm);
  background: var(--bg-subtle);
  color: var(--text-secondary);
  font-size: 13px;
}
.resource-grid {
  display: grid;
  grid-template-columns: repeat(3, minmax(0, 1fr));
  gap: 12px;
}
.variable-pair-grid {
  display: grid;
  grid-template-columns: minmax(0, 0.9fr) minmax(0, 1.4fr);
  gap: 10px;
}
.composer-accordion {
  border-bottom: 1px solid var(--border-light);
}
.composer-accordion:last-child {
  border-bottom: 0;
}
.composer-accordion__summary {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 12px;
  min-height: 46px;
  padding: 0 18px;
  cursor: pointer;
  list-style: none;
  transition: background-color 140ms ease;
}
.composer-accordion__summary:hover {
  background: var(--bg-subtle);
}
.composer-accordion__summary:focus-visible {
  outline: none;
  box-shadow: inset 0 0 0 2px rgb(var(--brand-primary-rgb) / 0.3);
}
.composer-accordion__summary::-webkit-details-marker {
  display: none;
}
.composer-accordion__title {
  display: inline-flex;
  align-items: center;
  gap: 8px;
  min-width: 0;
  font-size: 13px;
  font-weight: 600;
  color: var(--text-default);
}
.composer-accordion__icon {
  flex-shrink: 0;
  font-size: 15px;
  color: var(--el-color-primary);
}
.composer-status-pill {
  flex-shrink: 0;
  padding: 1px 7px;
  border: 1px solid var(--accent-subtle-border);
  border-radius: var(--radius-sm);
  background: var(--accent-subtle-bg);
  color: var(--accent-subtle-text);
  font-size: 11px;
  font-weight: 500;
  line-height: 1.5;
}
.composer-accordion__body {
  padding: 4px 18px 18px;
}
.details-chevron {
  font-size: 13px;
  transition: transform 160ms ease-out;
}
.composer-accordion[open] .details-chevron {
  transform: rotate(180deg);
}
:deep(.el-input-number) {
  width: 100%;
}
:deep(.runtime-setup > div) {
  min-width: 0;
  flex-wrap: wrap;
}
:deep(.runtime-setup > div > .el-input) {
  min-width: 0;
  flex: 1 1 12rem;
}
:deep(.runtime-setup > div > .el-button) {
  min-height: 40px;
}
@container (max-width: 420px) {
  .runtime-grid,
  .resource-grid,
  .variable-pair-grid {
    grid-template-columns: 1fr;
  }
}
</style>
