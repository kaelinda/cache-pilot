import { defineStore } from "pinia";
import { ref, computed } from "vue";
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

export interface CleanRuleInfo {
  name: string;
  path: string;
  size: number;
}

export const useCleanStore = defineStore("clean", () => {
  const cleaning = ref(false);
  const progress = ref<CleanProgress | null>(null);
  const result = ref<CleanResult | null>(null);
  const error = ref<string | null>(null);
  /** 本次清理选中的规则信息 */
  const selectedRules = ref<CleanRuleInfo[]>([]);
  /** 清理开始时间戳 (ms) */
  const startTime = ref(0);
  let unlistenProgress: UnlistenFn | null = null;
  let unlistenComplete: UnlistenFn | null = null;

  /** 当前正在处理的规则索引（基于 currentFile 路径前缀匹配） */
  const activeRuleIndex = computed(() => {
    if (!progress.value || selectedRules.value.length === 0) return -1;
    const cur = progress.value.currentFile;
    // 从后往前查找，找到最后一个匹配的规则
    for (let i = selectedRules.value.length - 1; i >= 0; i--) {
      if (cur.startsWith(selectedRules.value[i].path)) return i;
    }
    return 0;
  });

  async function startClean(paths: string[], moveToTrash: boolean, rules?: CleanRuleInfo[]) {
    cleaning.value = true;
    progress.value = null;
    result.value = null;
    error.value = null;
    selectedRules.value = rules ?? [];
    startTime.value = Date.now();

    unlistenProgress = await listen<CleanProgress>("clean:progress", (event) => {
      progress.value = event.payload;
    });

    unlistenComplete = await listen<CleanResult>("clean:complete", (event) => {
      result.value = event.payload;
      cleaning.value = false;
      cleanup();
    });

    try {
      await invoke("start_clean", { ruleIds: paths, moveToTrash });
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
    selectedRules.value = [];
    startTime.value = 0;
    cleanup();
  }

  function cleanup() {
    unlistenProgress?.();
    unlistenComplete?.();
    unlistenProgress = null;
    unlistenComplete = null;
  }

  return { cleaning, progress, result, error, selectedRules, startTime, activeRuleIndex, startClean, reset };
});
