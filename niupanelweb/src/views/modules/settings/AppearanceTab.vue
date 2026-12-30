<template>
  <div class="appearance-settings">
    <section>
      <h2>外观</h2>
      <div class="appearance-field">
        <span>主题色</span>
        <div class="flex flex-wrap items-center gap-2">
          <button
            v-for="color in colors"
            :key="color"
            type="button"
            class="color-swatch"
            :style="{ background: color }"
            :aria-label="`主题色 ${color}`"
            :aria-pressed="preferences.accent === color"
            @click="preferences.accent = color"
          >
            <span
              v-if="preferences.accent === color"
              class="i-ep-check"
              :style="{
                color: primaryVariables(color)['--button-primary-text'],
              }"
            ></span>
          </button>
          <el-color-picker
            :model-value="preferences.accent"
            @update:model-value="preferences.accent = $event || ''"
            color-format="hex"
            popper-class="appearance-color-picker"
            aria-label="自定义主题色"
            :show-alpha="false"
          />
          <el-button
            v-if="preferences.accent"
            text
            @click="preferences.accent = ''"
            >重置</el-button
          >
        </div>
      </div>
      <div class="appearance-field">
        <span>深色模式</span
        ><el-switch
          :model-value="app.isDark"
          aria-label="深色模式"
          @change="app.toggleDark()"
        />
      </div>
      <div class="appearance-field">
        <span>列表密度</span
        ><el-radio-group v-model="preferences.density"
          ><el-radio-button value="comfortable">标准</el-radio-button
          ><el-radio-button value="compact"
            >紧凑</el-radio-button
          ></el-radio-group
        >
      </div>
      <p v-if="themes.activeTheme" class="appearance-note">
        当前主题：{{ themes.activeTheme.name }}
      </p>
    </section>
    <section>
      <h2>手机导航</h2>
      <div
        v-for="(shortcut, index) in preferences.mobileShortcuts"
        :key="index"
        class="appearance-field"
      >
        <label :for="`mobile-shortcut-${index}`">入口 {{ index + 1 }}</label>
        <el-select
          :id="`mobile-shortcut-${index}`"
          :model-value="shortcut"
          class="!w-40"
          :aria-label="`手机导航入口 ${index + 1}`"
          @update:model-value="setShortcut(index, $event)"
        >
          <el-option
            v-for="item in shortcutOptions"
            :key="item.id"
            :label="item.title"
            :value="item.id"
          />
        </el-select>
      </div>
    </section>
  </div>
</template>

<script setup lang="ts">
import { computed } from "vue";
import { storeToRefs } from "pinia";
import { useAppearanceStore } from "@/stores/appearance";
import { useAppStore } from "@/stores/app";
import { usePluginThemesStore } from "@/stores/pluginThemes";
import { availableNavigation } from "@/layout/navigation";
import { primaryVariables } from "@/theme/palette";

const { preferences } = storeToRefs(useAppearanceStore());
const app = useAppStore();
const themes = usePluginThemesStore();
const colors = [
  "#2563eb",
  "#087f8c",
  "#16803c",
  "#b45309",
  "#be123c",
  "#7c3aed",
];
const shortcutOptions = computed(() =>
  availableNavigation().filter(
    (item) => !["overview", "tasks"].includes(item.id),
  ),
);
const setShortcut = (index: number, value: string) => {
  const previous = preferences.value.mobileShortcuts[index];
  const duplicate = preferences.value.mobileShortcuts.indexOf(value);
  if (duplicate !== -1) preferences.value.mobileShortcuts[duplicate] = previous;
  preferences.value.mobileShortcuts[index] = value;
};
</script>

<style scoped>
.appearance-settings {
  max-width: 720px;
}
section + section {
  margin-top: 32px;
  padding-top: 24px;
  border-top: 1px solid var(--border-light);
}
h2 {
  margin: 0 0 12px;
  font-size: 16px;
  font-weight: 600;
}
.appearance-field {
  display: flex;
  justify-content: space-between;
  align-items: center;
  flex-wrap: wrap;
  gap: 16px;
  padding: 14px 0;
  font-size: 14px;
}
.color-swatch {
  display: grid;
  place-items: center;
  width: 32px;
  height: 32px;
  border: 2px solid transparent;
  border-radius: 50%;
}
.color-swatch[aria-pressed="true"] {
  outline: 2px solid var(--text-default);
  outline-offset: 2px;
}
.color-swatch:focus-visible {
  outline: 2px solid var(--brand-primary);
  outline-offset: 3px;
}
.appearance-note {
  font-size: 12px;
  line-height: 1.6;
  color: var(--text-muted);
}
@media (max-width: 768px) {
  :global(.appearance-color-picker .el-color-picker-panel) {
    box-sizing: border-box;
    width: min(300px, calc(100vw - 24px));
  }
  :global(.appearance-color-picker .el-color-svpanel) {
    width: calc(100% - 32px);
  }
  :global(.appearance-color-picker .el-color-hue-slider.is-vertical) {
    width: 24px;
  }
  :global(
    .appearance-color-picker .el-color-picker-panel__footer .el-input__wrapper
  ),
  :global(.appearance-color-picker .el-color-picker-panel__footer .el-button) {
    min-height: 44px;
  }

  .color-swatch {
    width: 44px;
    height: 44px;
  }
  .appearance-field :deep(.el-select__wrapper),
  .appearance-field :deep(.el-button),
  .appearance-field :deep(.el-radio-button__inner) {
    min-height: 44px;
  }
  .appearance-field :deep(.el-color-picker__trigger) {
    width: 44px;
    height: 44px;
  }
}
</style>
