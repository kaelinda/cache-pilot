import { invoke } from "@tauri-apps/api/core";
import { useScanStore } from "@/stores/scan";
import { useCleanStore } from "@/stores/clean";

export function useFileActions() {
  const scan = useScanStore();
  const clean = useCleanStore();

  async function showInFinder(path: string) {
    try {
      await invoke("show_in_finder", { path });
    } catch (e) {
      console.error("Show in Finder failed:", e);
    }
  }

  function handleClean() {
    const selectedRules = scan.filteredGroups
      .flatMap((g) =>
        g.rules
          .filter((r) => r.checked)
          .map((r) => ({ name: r.name, path: r.path, size: r.size })),
      );
    if (selectedRules.length === 0) return;
    const selectedPaths = selectedRules.map((r) => r.path);
    scan.phase = "cleaning";
    clean.startClean(selectedPaths, true, selectedRules);
  }

  return { showInFinder, handleClean };
}
