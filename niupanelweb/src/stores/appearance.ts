import { watchEffect } from "vue";
import { defineStore } from "pinia";
import { useStorage } from "@vueuse/core";
import { useAppStore } from "./app";
import { usePluginThemesStore } from "./pluginThemes";
import { storageKey } from "@/utils/storage";
import { primaryVariables } from "@/theme/palette";

export const useAppearanceStore = defineStore("appearance", () => {
  const preferences = useStorage(storageKey("appearance"), {
    accent: "",
    density: "comfortable",
    navigationCollapsed: false,
    mobileShortcuts: ["files", "apps"],
    favorites: [] as string[],
  });
  const app = useAppStore();
  const themes = usePluginThemesStore();
  let appliedVariables: string[] = [];

  watchEffect(() => {
    const root = document.documentElement;
    root.dataset.density = preferences.value.density;
    for (const variable of appliedVariables)
      root.style.removeProperty(variable);
    const palette = app.isDark
      ? themes.activeTheme?.theme.dark
      : themes.activeTheme?.theme.light;
    const variables = preferences.value.accent
      ? primaryVariables(
          preferences.value.accent,
          app.isDark,
          palette?.bg_card ?? undefined,
        )
      : {};
    appliedVariables = Object.keys(variables);
    for (const [name, value] of Object.entries(variables))
      root.style.setProperty(name, value);
  });

  const toggleFavorite = (id: string) => {
    const favorites = preferences.value.favorites;
    preferences.value.favorites = favorites.includes(id)
      ? favorites.filter((item) => item !== id)
      : [...favorites, id];
  };

  return { preferences, toggleFavorite };
});
