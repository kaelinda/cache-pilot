import { createApp } from "vue";
import { createPinia } from "pinia";
import { listen } from "@tauri-apps/api/event";
import { getCurrentWindow } from "@tauri-apps/api/window";
import App from "./App.vue";
import router from "./router";
import { useCleanStore, useScanStore, type CleanRuleInfo } from "@/stores";
import "./style.css";

const SETTINGS_KEY = "cachepilot-settings";
const DEFAULT_SCENE_ROUTE = "/general/basic";
const DEFAULT_SCENE = "general_basic";
const window = getCurrentWindow();

function loadSettings() {
  const defaults = {
    minimizeToTray: true,
    moveToTrash: true,
  };

  const saved = localStorage.getItem(SETTINGS_KEY);
  if (!saved) return defaults;

  try {
    return { ...defaults, ...JSON.parse(saved) };
  } catch {
    return defaults;
  }
}

async function setupTrayInteractions(pinia: ReturnType<typeof createPinia>) {
  const scan = useScanStore(pinia);
  const clean = useCleanStore(pinia);

  await window.onCloseRequested(async (event) => {
    if (!loadSettings().minimizeToTray) {
      return;
    }

    event.preventDefault();
    await window.hide();
  });

  await listen("tray:quick-scan", async () => {
    if (scan.phase === "scanning" || clean.cleaning) return;

    scan.reset();
    clean.reset();
    scan.setMode("balanced");
    await router.push(DEFAULT_SCENE_ROUTE);
    await scan.startScan(DEFAULT_SCENE);
  });

  await listen("tray:quick-clean", async () => {
    if (scan.phase === "scanning" || clean.cleaning) return;

    scan.reset();
    clean.reset();
    scan.setMode("safe");
    await router.push(DEFAULT_SCENE_ROUTE);
    await scan.startScan(DEFAULT_SCENE);

    const selectedRules: CleanRuleInfo[] = scan.filteredGroups.flatMap((group) =>
      group.rules
        .filter((rule) => rule.checked)
        .map((rule) => ({ name: rule.name, path: rule.path, size: rule.size })),
    );

    if (selectedRules.length === 0) {
      return;
    }

    scan.phase = "cleaning";
    await clean.startClean(
      selectedRules.map((rule) => rule.path),
      loadSettings().moveToTrash,
      selectedRules,
    );
  });
}

const app = createApp(App);
const pinia = createPinia();
app.use(pinia);
app.use(router);

router.isReady().then(async () => {
  await setupTrayInteractions(pinia);
  app.mount("#app");
});
