import { onMounted, onUnmounted, watch } from "vue";
import { useRouter } from "vue-router";
import { useAppStore } from "@/stores/app";
import { isNativePlatform } from "@/utils/nativePlatform";

export function useNativeShell() {
  const app = useAppStore();
  const router = useRouter();
  let backListener: { remove: () => Promise<void> } | undefined;
  let stopTheme: (() => void) | undefined;
  onMounted(async () => {
    if (!isNativePlatform()) return;
    const [{ App }, { StatusBar, Style }, { Capacitor }] = await Promise.all([
      import("@capacitor/app"),
      import("@capacitor/status-bar"),
      import("@capacitor/core"),
    ]);
    backListener = await App.addListener(
      "backButton",
      async ({ canGoBack }) => {
        if (await app.handleBack()) return;
        if (canGoBack) router.back();
        else await App.exitApp();
      },
    );
    await StatusBar.setOverlaysWebView({ overlay: false });
    stopTheme = watch(
      () => app.isDark,
      (dark) => {
        void StatusBar.setStyle({ style: dark ? Style.Dark : Style.Light });
        void StatusBar.setBackgroundColor({
          color: dark ? "#17212b" : "#ffffff",
        });
      },
      { immediate: true },
    );
    if (
      Capacitor.getPlatform() === "ios" &&
      /iPhone/.test(navigator.userAgent)
    ) {
      const { Keyboard } = await import("@capacitor/keyboard");
      await Keyboard.setAccessoryBarVisible({ isVisible: true });
    }
  });
  onUnmounted(() => {
    void backListener?.remove();
    stopTheme?.();
  });
}
