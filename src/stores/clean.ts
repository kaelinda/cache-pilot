import { defineStore } from "pinia";
import { ref } from "vue";
import { invoke } from "@tauri-apps/api/core";
import { listen, type UnlistenFn } from "@tauri-apps/api/event";

export interface CleanProgress {
  currentFile: string;
  cleanedFiles: number;
  totalFiles: number;
  cleanedSize: number;
  totalSize: number;
  progress: number;
}

export interface CleanResult {
  cleanedSize: number;
  cleanedFiles: number;
  failedFiles: number;
  duration: number;
  errors: string[];
}

export const useCleanStore = defineStore("clean", () => {
  const cleaning = ref(false);
  const progress = ref<CleanProgress | null>(null);
  const result = ref<CleanResult | null>(null);
  const error = ref<string | null>(null);
  let unlistenProgress: UnlistenFn | null = null;
  let unlistenComplete: UnlistenFn | null = null;

  async function startClean(ruleIds: string[], moveToTrash: boolean) {
    cleaning.value = true;
    progress.value = null;
    result.value = null;
    error.value = null;

    unlistenProgress = await listen<CleanProgress>("clean:progress", (event) => {
      progress.value = event.payload;
    });

    unlistenComplete = await listen<CleanResult>("clean:complete", (event) => {
      result.value = event.payload;
      cleaning.value = false;
      cleanup();
    });

    try {
      await invoke("start_clean", { ruleIds, moveToTrash });
    } catch (e) {
      error.value = String(e);
      cleaning.value = false;
      cleanup();
    }
  }

  function reset() {
    cleaning.value = false;
    progress.value = null;
    result.value = null;
    error.value = null;
    cleanup();
  }

  function cleanup() {
    unlistenProgress?.();
    unlistenComplete?.();
    unlistenProgress = null;
    unlistenComplete = null;
  }

  return { cleaning, progress, result, error, startClean, reset };
});
