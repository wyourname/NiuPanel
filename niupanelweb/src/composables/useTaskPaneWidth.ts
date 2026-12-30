import { onUnmounted, type Ref } from "vue";
import { useStorage } from "@vueuse/core";
import { storageKey } from "@/utils/storage";

export function useTaskPaneWidth(pane: Ref<HTMLElement | null>) {
  const width = useStorage(storageKey("task_pane_width"), 340);
  const resize = (value: number) => {
    const available = pane.value!.parentElement!.clientWidth;
    width.value = Math.round(Math.max(280, Math.min(value, available * 0.42)));
  };
  let stopDrag = () => {};
  const startResize = (event: PointerEvent) => {
    const start = event.clientX;
    const initial = pane.value!.clientWidth;
    const move = (next: PointerEvent) => resize(initial + next.clientX - start);
    stopDrag = () => {
      window.removeEventListener("pointermove", move);
      window.removeEventListener("pointerup", stopDrag);
    };
    window.addEventListener("pointermove", move);
    window.addEventListener("pointerup", stopDrag, { once: true });
    event.preventDefault();
  };
  onUnmounted(() => stopDrag());
  return { width, resize, startResize };
}
