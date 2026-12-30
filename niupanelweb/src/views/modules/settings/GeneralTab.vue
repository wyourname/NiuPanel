<template>
  <div class="space-y-6">
    <section class="space-y-4">
      <div class="flex items-center justify-between gap-3">
        <h4 class="text-[14px] font-semibold text-default">基础配置</h4>
        <el-button
          type="primary"
          :loading="saving"
          @click="handleSave"
          class="!h-8 !rounded-md !px-3 !text-[12px] font-semibold"
        >
          <div class="i-ep-check mr-1 text-sm"></div>
          保存修改
        </el-button>
      </div>

      <div
        class="settings-form-grid grid grid-cols-1 md:grid-cols-2 lg:grid-cols-3 gap-5"
      >
        <div class="space-y-1.5">
          <label class="label-xs">系统名称</label>
          <el-input
            v-model="form.name"
            aria-label="系统名称"
            placeholder="NiuPanel"
            class="modern-input"
          />
        </div>
        <div class="space-y-1.5">
          <label class="label-xs">Logo URL</label>
          <el-input
            v-model="form.logo"
            aria-label="Logo URL"
            placeholder="https://..."
            class="modern-input"
          />
        </div>
        <div class="space-y-1.5">
          <label class="label-xs">时区</label>
          <el-select
            v-model="form.timezone"
            aria-label="时区"
            class="w-full modern-input"
          >
            <el-option label="Asia/Shanghai" value="Asia/Shanghai" />
            <el-option label="UTC" value="UTC" />
          </el-select>
        </div>
      </div>
    </section>

    <section class="space-y-4 border-t border-light pt-6">
      <div class="flex items-center gap-2">
        <h4 class="text-[14px] font-semibold text-default">并发与性能</h4>
      </div>

      <div
        class="settings-form-grid grid grid-cols-1 md:grid-cols-2 lg:grid-cols-3 gap-5"
      >
        <div class="space-y-1.5">
          <label class="label-xs">并发限制</label>
          <div class="flex items-center gap-2">
            <el-input-number
              v-model="form.max_concurrency"
              aria-label="并发限制"
              :min="1"
              :max="50"
              class="!w-full modern-number"
              controls-position="right"
            />
            <span class="w-8 shrink-0 text-xs font-medium text-muted">任务</span>
          </div>
        </div>

        <div class="space-y-1.5">
          <label class="label-xs">日志保留</label>
          <div class="flex items-center gap-2">
            <el-input-number
              v-model="form.log_retention_days"
              aria-label="日志保留天数"
              :min="1"
              :max="365"
              class="!w-full modern-number"
              controls-position="right"
            />
            <span class="w-8 shrink-0 text-xs font-medium text-muted">天</span>
          </div>
        </div>

        <div class="space-y-1.5">
          <label class="label-xs">GitHub 代理</label>
          <el-input
            v-model="form.github_proxy_url"
            aria-label="GitHub 代理"
            placeholder="https://ghproxy.com/"
            class="modern-input"
          />
        </div>
      </div>
    </section>

    <section class="space-y-4 border-t border-light pt-6">
      <div class="flex items-center gap-2">
        <h4 class="text-[14px] font-semibold text-default">包管理镜像</h4>
      </div>

      <div class="settings-form-grid grid grid-cols-1 md:grid-cols-2 gap-5">
        <div class="space-y-1.5">
          <label class="label-xs">Python (UV) 镜像</label>
          <el-input
            v-model="form.uv_python_mirror"
            aria-label="Python 镜像"
            placeholder="https://..."
            class="modern-input"
          />
        </div>
        <div class="space-y-1.5">
          <label class="label-xs">Node (pnpm runtime) 镜像</label>
          <el-input
            v-model="form.pnpm_node_dist_mirror"
            aria-label="Node 镜像"
            placeholder="https://..."
            class="modern-input"
          />
        </div>
        <div class="space-y-1.5">
          <label class="label-xs">pnpm Registry 镜像</label>
          <el-input
            v-model="form.npm_registry_mirror"
            aria-label="pnpm Registry 镜像"
            placeholder="https://registry.npmjs.org/"
            class="modern-input"
          />
        </div>
      </div>
    </section>
  </div>
</template>

<script setup lang="ts">
import { ref, reactive, onMounted } from "vue";
import { ElMessage } from "element-plus";
import * as settingsApi from "../../../api/settings";
import { useSystemSettings } from "../../../composables/useSystemSettings";
import type { GeneralSettings, SettingItem } from "@/types";

const { updateSystemSettingsState } = useSystemSettings();
const saving = ref(false);

const form = reactive<GeneralSettings>({
  name: "",
  logo: "",
  timezone: "Asia/Shanghai",
  max_concurrency: 5,
  log_retention_days: 15,
  github_proxy_url: "",
  uv_python_mirror: "",
  uv_pypi_mirror: "",
  default_python_version: "",
  default_node_version: "",
  pnpm_node_dist_mirror: "",
  npm_registry_mirror: "https://registry.npmmirror.com/",
});

const toSettingsMap = (items: SettingItem[]) =>
  new Map(items.map((item) => [item.key, item.value]));

const applySettingIfPresent = <K extends keyof GeneralSettings>(
  key: string,
  field: K,
  settings: Map<string, string>,
  transform: (value: string) => GeneralSettings[K] = (value) =>
    value as GeneralSettings[K],
) => {
  const value = settings.get(key);
  if (value !== undefined) form[field] = transform(value);
};

const load = async () => {
  try {
    const res = await settingsApi.getSettings();
    if (res.data) {
      const settings = toSettingsMap(res.data);
      applySettingIfPresent("system.name", "name", settings);
      applySettingIfPresent("system.logo", "logo", settings);
      applySettingIfPresent("system.timezone", "timezone", settings);
      applySettingIfPresent(
        "system.max_concurrency",
        "max_concurrency",
        settings,
        Number,
      );
      applySettingIfPresent(
        "system.log_retention_days",
        "log_retention_days",
        settings,
        Number,
      );
      applySettingIfPresent(
        "system.github_proxy_url",
        "github_proxy_url",
        settings,
      );
      applySettingIfPresent(
        "system.uv_python_mirror",
        "uv_python_mirror",
        settings,
      );
      applySettingIfPresent(
        "system.uv_pypi_mirror",
        "uv_pypi_mirror",
        settings,
      );
      applySettingIfPresent(
        "system.default_python_version",
        "default_python_version",
        settings,
      );
      applySettingIfPresent(
        "system.default_node_version",
        "default_node_version",
        settings,
      );
      applySettingIfPresent(
        "system.fnm_node_dist_mirror",
        "pnpm_node_dist_mirror",
        settings,
      );
      applySettingIfPresent(
        "system.pnpm_node_dist_mirror",
        "pnpm_node_dist_mirror",
        settings,
      );
      applySettingIfPresent(
        "system.npm_registry_mirror",
        "npm_registry_mirror",
        settings,
      );
    }
  } catch (e) {}
};

const handleSave = async () => {
  saving.value = true;
  try {
    await settingsApi.updateGeneralSettings({ ...form });
    updateSystemSettingsState(form.name, form.logo);
    ElMessage.success("基础设置已保存");
  } finally {
    saving.value = false;
  }
};

onMounted(load);
</script>
