import { ref, onMounted, onUnmounted } from "vue";
import { invoke } from "@tauri-apps/api/core";
import type { SystemInfo } from "@/types";

export function useSystemMonitor(intervalMs = 3000) {
  const systemInfo = ref<SystemInfo | null>(null);
  const error = ref<string | null>(null);
  const loading = ref(false);
  let timer: ReturnType<typeof setInterval> | null = null;

  async function refresh() {
    loading.value = true;
    try {
      systemInfo.value = await invoke<SystemInfo>("get_system_info");
      error.value = null;
    } catch (e) {
      error.value = String(e);
    } finally {
      loading.value = false;
    }
  }

  onMounted(() => {
    refresh();
    timer = setInterval(refresh, intervalMs);
  });

  onUnmounted(() => {
    if (timer) clearInterval(timer);
  });

  return { systemInfo, error, loading, refresh };
}
