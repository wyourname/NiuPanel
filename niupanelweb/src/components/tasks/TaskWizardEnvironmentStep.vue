<template>
  <div class="flex min-w-0 flex-col gap-4 sm:gap-6">
    <section
      v-if="props.section === 'runtime' || props.section === 'all'"
      class="min-w-0 border-b border-light pb-4"
    >
      <div class="label-xs mb-3 flex items-center gap-2 sm:mb-4">
        <div class="i-ep-cpu text-primary" aria-hidden="true"></div>
        运行环境
      </div>
      <div class="min-w-0 space-y-4">
        <div class="grid min-w-0 grid-cols-1 gap-3 sm:grid-cols-2">
          <label class="block min-w-0">
            <span class="mb-1.5 block text-xs font-semibold text-muted"
              >环境类型</span
            >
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
            <span class="mb-1.5 block text-xs font-semibold text-muted"
              >环境版本</span
            >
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
            <span class="mb-1.5 block text-xs font-semibold text-muted"
              >环境版本</span
            >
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
      </div>
    </section>

    <section
      v-if="props.section === 'options' || props.section === 'all'"
      class="min-w-0"
      aria-label="任务选项"
    >
      <details
        class="min-w-0 border-y border-light"
        :open="optionsOpen"
        @toggle="optionsOpen = ($event.target as HTMLDetailsElement).open"
      >
        <summary
          class="flex min-h-11 cursor-pointer list-none items-center justify-between gap-3 py-2 focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-primary/30"
        >
          <span class="label-xs flex min-w-0 items-center gap-2">
            <span class="i-ep-setting text-primary" aria-hidden="true"></span>
            <span>依赖与环境变量</span>
            <span v-if="hasConfiguredOptions" class="font-normal text-muted"
              >已配置</span
            >
          </span>
          <span
            class="details-chevron i-ep-arrow-down shrink-0 text-muted"
            aria-hidden="true"
          ></span>
        </summary>

        <div class="min-w-0 space-y-5 pb-4 pt-2">
          <label class="block min-w-0">
            <span class="mb-1.5 block text-xs font-semibold text-muted"
              >任务依赖</span
            >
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
              class="mb-3 flex min-w-0 flex-col gap-3 sm:flex-row sm:items-center sm:justify-between"
            >
              <div class="min-w-0">
                <div class="label-xs flex items-center gap-2">
                  <div
                    class="i-ep-set-up text-primary"
                    aria-hidden="true"
                  ></div>
                  环境变量
                </div>
                <p class="mt-1 text-xs leading-4 text-muted">
                  每行一个变量，任务运行时会注入对应的 Key 和 Value。
                </p>
              </div>
              <div
                class="grid min-h-11 w-full grid-cols-2 rounded-md border border-light bg-base p-0.5 sm:w-auto sm:shrink-0"
                role="group"
                aria-label="变量输入方式"
              >
                <button
                  type="button"
                  class="min-h-11 rounded px-3 py-1.5 text-xs font-bold transition-colors focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-primary/30 sm:min-w-16"
                  :class="
                    variableMode === 'bulk'
                      ? 'bg-card text-primary shadow-sm'
                      : 'text-muted hover:text-default'
                  "
                  :aria-pressed="variableMode === 'bulk'"
                  @click="emit('update:variableMode', 'bulk')"
                >
                  批量
                </button>
                <button
                  type="button"
                  class="min-h-11 rounded px-3 py-1.5 text-xs font-bold transition-colors focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-primary/30 sm:min-w-16"
                  :class="
                    variableMode === 'list'
                      ? 'bg-card text-primary shadow-sm'
                      : 'text-muted hover:text-default'
                  "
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
                :rows="5"
                :placeholder="'KEY=VALUE\nAPI_TOKEN=...'"
                class="w-full modern-input font-mono !text-xs"
                @update:model-value="
                  emit('update:variablesBulk', String($event))
                "
              />
            </div>
            <div v-else class="min-w-0">
              <article
                v-for="(variable, index) in variablesList"
                :key="index"
                class="min-w-0 border-b border-light py-3 first:pt-0"
              >
                <header class="mb-3 flex items-center justify-between gap-3">
                  <span class="font-mono text-xs font-semibold text-muted"
                    >变量 {{ index + 1 }}</span
                  >
                  <button
                    type="button"
                    class="flex min-h-11 min-w-11 shrink-0 cursor-pointer items-center justify-center rounded-md text-muted transition-colors hover:bg-rose-500/10 hover:text-rose-500 focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-rose-500/30"
                    title="删除变量"
                    aria-label="删除变量"
                    @click="variablesList.splice(index, 1)"
                  >
                    <div class="i-ep-delete text-base" aria-hidden="true"></div>
                  </button>
                </header>
                <div
                  class="grid min-w-0 gap-3 sm:grid-cols-[minmax(0,0.9fr)_minmax(0,1.6fr)]"
                >
                  <label class="block min-w-0">
                    <span class="mb-1.5 block text-xs font-semibold text-muted"
                      >变量名</span
                    >
                    <el-input
                      v-model="variable.key"
                      placeholder="例如 API_TOKEN"
                      class="w-full modern-input font-mono !text-xs"
                    />
                  </label>
                  <label class="block min-w-0">
                    <span class="mb-1.5 block text-xs font-semibold text-muted"
                      >变量值</span
                    >
                    <el-input
                      v-model="variable.value"
                      type="textarea"
                      :autosize="{ minRows: 2, maxRows: 5 }"
                      placeholder="输入变量值"
                      class="w-full modern-input font-mono !text-xs"
                    />
                  </label>
                </div>
              </article>
              <button
                type="button"
                class="flex min-h-11 w-full cursor-pointer items-center justify-center gap-1.5 rounded-md border border-dashed border-light px-3 py-2 text-xs font-bold text-muted transition-colors hover:border-primary/30 hover:bg-hover hover:text-primary focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-primary/30"
                @click="variablesList.push({ key: '', value: '' })"
              >
                <span class="i-ep-plus text-sm" aria-hidden="true"></span>
                添加环境变量
              </button>
              <p class="mt-2 text-center text-xs text-muted">
                已添加 {{ variablesList.length }} 项
              </p>
            </div>
          </div>
        </div>
      </details>

      <details
        class="min-w-0 border-b border-light"
        :open="resourcesOpen"
        @toggle="resourcesOpen = ($event.target as HTMLDetailsElement).open"
      >
        <summary
          class="flex min-h-11 cursor-pointer list-none items-center justify-between gap-3 py-2 focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-primary/30"
        >
          <span class="label-xs flex min-w-0 items-center gap-2">
            <span class="i-ep-odometer text-primary" aria-hidden="true"></span>
            <span>资源限制</span>
            <span v-if="hasConfiguredResources" class="font-normal text-muted"
              >已配置</span
            >
          </span>
          <span
            class="details-chevron i-ep-arrow-down shrink-0 text-muted"
            aria-hidden="true"
          ></span>
        </summary>
        <div class="min-w-0 space-y-4 pb-4 pt-2">
          <div class="grid min-w-0 grid-cols-1 gap-3 sm:grid-cols-3">
            <label class="block min-w-0">
              <span class="mb-1.5 block text-xs font-semibold text-muted"
                >CPU (%)</span
              >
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
              <span class="mb-1.5 block text-xs font-semibold text-muted"
                >超时 (秒)</span
              >
              <el-input-number
                v-model="form.timeout_sec"
                aria-label="超时秒数"
                :min="0"
                class="!w-full"
                controls-position="right"
              />
            </label>
            <label class="block min-w-0">
              <span class="mb-1.5 block text-xs font-semibold text-muted"
                >内存 (MB)</span
              >
              <el-input-number
                v-model="form.memory_limit"
                aria-label="内存限制 MB"
                :min="0"
                class="!w-full"
                controls-position="right"
              />
            </label>
          </div>
          <div class="flex items-center gap-1 text-xs text-muted">
            <div class="i-ep-warning" aria-hidden="true"></div>
            设置为 0 表示不应用资源配额限制
          </div>
        </div>
      </details>
    </section>
  </div>
</template>

<script setup lang="ts">
import { computed, ref, watch } from "vue";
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
  }>(),
  { section: "all" },
);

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

const optionsOpen = ref(false);
const resourcesOpen = ref(false);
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
:deep(.el-input__wrapper),
:deep(.el-select__wrapper) {
  min-height: 44px;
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
  min-height: 44px;
}

summary::-webkit-details-marker {
  display: none;
}

.details-chevron {
  transition: transform 160ms ease-out;
}

details[open] .details-chevron {
  transform: rotate(180deg);
}
</style>
