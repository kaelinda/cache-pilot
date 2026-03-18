import { onMounted, onUnmounted, ref } from "vue";
import { listen, type UnlistenFn } from "@tauri-apps/api/event";

export function useTauriEvent<T>(eventName: string) {
  const data = ref<T | null>(null);
  let unlisten: UnlistenFn | null = null;

  onMounted(async () => {
    unlisten = await listen<T>(eventName, (event) => {
      data.value = event.payload;
    });
  });

  onUnmounted(() => {
    unlisten?.();
  });

  return { data };
}
