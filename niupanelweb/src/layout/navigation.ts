import { workspaceAppMap } from "@/workspace/apps";
import { hasPermission } from "@/utils/permission";

const entries = [
  { id: "overview", group: "常用", permission: "" },
  { id: "tasks", group: "常用", permission: "task:read" },
  { id: "variables", group: "常用", permission: "variable:read" },
  { id: "files", group: "常用", permission: "file:read" },
  { id: "environments", group: "工具", permission: "env:read" },
  { id: "apps", group: "工具", permission: "" },
  { id: "extensions", group: "系统", permission: "setting:read" },
  { id: "git", group: "工具", permission: "git:read" },
  { id: "share", group: "工具", permission: "share:read" },
  { id: "terminal", group: "工具", permission: "terminal:access" },
  { id: "settings", group: "系统", permission: "setting:read" },
] as const;

export const navigationItems = entries.map((item) => ({
  ...workspaceAppMap.get(item.id)!,
  ...item,
}));
export const availableNavigation = () =>
  navigationItems.filter(
    (item) => !item.permission || hasPermission(item.permission),
  );

/** Shared desktop Dock policy for the Dock itself and overflow navigation. */
export const desktopDockEntries = (
  items: ReturnType<typeof availableNavigation>,
  preferences: { favorites: readonly string[]; navigationCollapsed: boolean },
  routeName: string | symbol | null | undefined,
) => {
  const ids = [
    ...new Set([
      "tasks",
      "files",
      "variables",
      "apps",
      ...preferences.favorites,
    ]),
  ];
  return ids.flatMap((id) => {
    const item = items.find((entry) => entry.id === id);
    if (!item) return [];
    return !preferences.navigationCollapsed ||
      item.id === "tasks" ||
      item.routeName === routeName ||
      preferences.favorites.includes(item.id)
      ? [item]
      : [];
  });
};
