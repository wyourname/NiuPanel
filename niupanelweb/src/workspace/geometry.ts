import type {
  TaskEditorWindowMode,
  TaskEditorWindowPayload,
  WorkspaceWindow,
  WorkspaceWindowBounds,
} from "@/types/workspace";

export type WorkspaceAreaSize = Pick<WorkspaceWindowBounds, "width" | "height">;
const taskWizardWindowWidth = 1040;

export const defaultBounds = (
  area: WorkspaceWindowBounds,
  offset: number,
): WorkspaceWindowBounds => {
  const width = Math.min(1000, area.width - offset);
  const height = Math.min(720, area.height - offset);
  return {
    x: area.x + (area.width - width) / 2,
    y: area.y + (area.height - height) / 2,
    width,
    height,
  };
};

export const getTaskEditorBounds = (
  area: WorkspaceWindowBounds,
  mode: TaskEditorWindowMode,
  offset: number,
): WorkspaceWindowBounds => {
  if (mode === "script") {
    return {
      x: area.x + Math.max(0, Math.floor((area.width - 1120) / 2)) + offset,
      y: area.y + 12 + offset,
      width: Math.min(1120, area.width - offset),
      height: Math.min(740, area.height - 24 - offset),
    };
  }

  if (mode === "variables") {
    return {
      x: area.x + Math.max(0, Math.floor((area.width - 980) / 2)) + offset,
      y: area.y + 18 + offset,
      width: Math.min(980, area.width - offset),
      height: Math.min(680, area.height - 28 - offset),
    };
  }

  if (mode === "cron") {
    return {
      x: area.x + Math.max(0, Math.floor((area.width - 620) / 2)) + offset,
      y: area.y + 32 + offset,
      width: Math.min(620, area.width - offset),
      height: Math.min(560, area.height - 40 - offset),
    };
  }

  return {
    x:
      area.x +
      Math.max(0, Math.floor((area.width - taskWizardWindowWidth) / 2)) +
      offset,
    y: area.y + 18 + offset,
    width: Math.min(taskWizardWindowWidth, area.width - offset),
    height: Math.min(700, area.height - 30 - offset),
  };
};

export const getFileEditorBounds = (
  area: WorkspaceWindowBounds,
  offset: number,
): WorkspaceWindowBounds => {
  const width = Math.min(1120, area.width - offset);
  const height = Math.min(760, area.height - offset);

  return {
    x: area.x + Math.max(0, Math.floor((area.width - width) / 2)) + offset,
    y: area.y + 12 + offset,
    width,
    height,
  };
};

export const getTaskEditorWindowMode = (
  target: WorkspaceWindow,
): TaskEditorWindowMode | null => {
  if (target.appId !== "task-editor") return null;
  return (target.payload as TaskEditorWindowPayload).mode;
};

export const getRestoredWindowBounds = (
  area: WorkspaceWindowBounds,
  target: WorkspaceWindow,
  offset: number,
): WorkspaceWindowBounds => {
  const taskEditorMode = getTaskEditorWindowMode(target);
  if (taskEditorMode) return getTaskEditorBounds(area, taskEditorMode, offset);
  if (target.appId === "file-editor") return getFileEditorBounds(area, offset);
  return defaultBounds(area, offset);
};
