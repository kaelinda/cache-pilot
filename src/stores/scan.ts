import { defineStore } from "pinia";
import { ref, computed } from "vue";
import { invoke } from "@tauri-apps/api/core";
import { listen, type UnlistenFn } from "@tauri-apps/api/event";
import type { ScanPhase, ScanResult, ScanProgress, RuleGroup, CleanMode } from "@/types";

export const useScanStore = defineStore("scan", () => {
  const phase = ref<ScanPhase>("idle");
  const progress = ref<ScanProgress | null>(null);
  const result = ref<ScanResult | null>(null);
  const activeMode = ref<CleanMode>("balanced");
  const error = ref<string | null>(null);
  let unlistenProgress: UnlistenFn | null = null;
  let unlistenComplete: UnlistenFn | null = null;

  const filteredGroups = computed<RuleGroup[]>(() => {
    if (!result.value) return [];
    return result.value.groups.map((group) => ({
      ...group,
      rules: group.rules.filter((rule) => {
        if (activeMode.value === "safe") return rule.safetyLevel === "safe";
        if (activeMode.value === "balanced") return rule.safetyLevel !== "deep";
        return true;
      }),
    })).filter((g) => g.rules.length > 0);
  });

  const filteredTotalSize = computed(() =>
    filteredGroups.value.reduce(
      (sum, g) => sum + g.rules.reduce((s, r) => s + r.size, 0),
      0
    )
  );

  const selectedSize = computed(() =>
    filteredGroups.value.reduce(
      (sum, g) =>
        sum + g.rules.filter((r) => r.checked).reduce((s, r) => s + r.size, 0),
      0
    )
  );

  async function startScan(scene: string) {
    phase.value = "scanning";
    progress.value = null;
    result.value = null;
    error.value = null;

    unlistenProgress = await listen<ScanProgress>("scan:progress", (event) => {
      progress.value = event.payload;
    });

    unlistenComplete = await listen<ScanResult>("scan:complete", (event) => {
      result.value = event.payload;
      phase.value = "scan_complete";
      cleanup();
    });

    try {
      await invoke("start_scan", { scene });
    } catch (e) {
      error.value = String(e);
      phase.value = "idle";
      cleanup();
    }
  }

  async function cancelScan() {
    try {
      await invoke("cancel_scan");
    } catch (_) {
      // ignore
    }
    phase.value = "idle";
    cleanup();
  }

  function setMode(mode: CleanMode) {
    activeMode.value = mode;
  }

  function toggleRule(groupId: string, ruleId: string) {
    if (!result.value) return;
    const group = result.value.groups.find((g) => g.id === groupId);
    if (!group) return;
    const rule = group.rules.find((r) => r.id === ruleId);
    if (rule) rule.checked = !rule.checked;
  }

  function toggleGroup(groupId: string) {
    if (!result.value) return;
    const group = result.value.groups.find((g) => g.id === groupId);
    if (!group) return;
    const allChecked = group.rules.every((r) => r.checked);
    group.rules.forEach((r) => (r.checked = !allChecked));
  }

  function reset() {
    phase.value = "idle";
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

  return {
    phase,
    progress,
    result,
    activeMode,
    error,
    filteredGroups,
    filteredTotalSize,
    selectedSize,
    startScan,
    cancelScan,
    setMode,
    toggleRule,
    toggleGroup,
    reset,
  };
});
