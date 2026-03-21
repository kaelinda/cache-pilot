<script setup lang="ts">
import { ref, watch, onMounted, onUnmounted } from "vue";
import { Dialog, DialogContent } from "@/components/ui/dialog";
import { Switch } from "@/components/ui/switch";
import { Button } from "@/components/ui/button";
import {
  Settings,
  Cpu,
  MemoryStick,
  HardDrive,
  Timer,
  Monitor,
  Database,
  Wifi,
  RefreshCw,
  ChevronDown,
} from "lucide-vue-next";

const props = defineProps<{ open: boolean }>();
const emit = defineEmits<{
  (e: "update:open", value: boolean): void;
  (e: "save", config: OverviewConfig): void;
}>();

export interface OverviewConfig {
  metrics: {
    cpu: boolean;
    memory: boolean;
    disk: boolean;
    uptime: boolean;
  };
  panels: {
    systemInfo: boolean;
    storage: boolean;
    network: boolean;
  };
  refresh: {
    autoRefresh: boolean;
    interval: number;
  };
}

const defaultConfig: OverviewConfig = {
  metrics: { cpu: true, memory: true, disk: true, uptime: false },
  panels: { systemInfo: true, storage: true, network: true },
  refresh: { autoRefresh: true, interval: 30 },
};

const config = ref<OverviewConfig>(structuredClone(defaultConfig));

const intervals = [5, 10, 15, 30, 60];
const showIntervalDropdown = ref(false);

watch(
  () => props.open,
  (v) => {
    if (v) {
      // Load saved config from localStorage
      const saved = localStorage.getItem("overview-config");
      if (saved) {
        try {
          config.value = JSON.parse(saved);
        } catch {
          config.value = structuredClone(defaultConfig);
        }
      }
    }
    showIntervalDropdown.value = false;
  }
);

function resetDefaults() {
  config.value = structuredClone(defaultConfig);
}

function save() {
  localStorage.setItem("overview-config", JSON.stringify(config.value));
  emit("save", config.value);
  emit("update:open", false);
}

function selectInterval(val: number) {
  config.value.refresh.interval = val;
  showIntervalDropdown.value = false;
}

// 点击外部关闭下拉菜单
function handleClickOutside(e: MouseEvent) {
  const target = e.target as HTMLElement;
  if (showIntervalDropdown.value && !target.closest("[data-interval-dropdown]")) {
    showIntervalDropdown.value = false;
  }
}

function handleKeydown(e: KeyboardEvent) {
  if (showIntervalDropdown.value && e.key === "Escape") {
    e.stopPropagation();
    showIntervalDropdown.value = false;
  }
}

onMounted(() => {
  document.addEventListener("click", handleClickOutside);
  document.addEventListener("keydown", handleKeydown);
});
onUnmounted(() => {
  document.removeEventListener("click", handleClickOutside);
  document.removeEventListener("keydown", handleKeydown);
});
</script>

<template>
  <Dialog :open="open" @update:open="emit('update:open', $event)">
    <DialogContent
      class="max-w-[480px] gap-0 overflow-hidden rounded-2xl border border-border bg-card p-0 shadow-lg"
    >
      <!-- Header -->
      <div
        class="flex items-center justify-between border-b border-border px-6 py-[22px]"
      >
        <div class="flex items-center gap-2.5">
          <Settings class="h-5 w-5 text-muted-foreground" />
          <span class="text-base font-semibold text-card-foreground"
            >自定义概览页</span
          >
        </div>
      </div>

      <!-- Description -->
      <div class="px-6 pt-4">
        <p class="text-[13px] text-muted-foreground">
          选择在概览页面中显示的信息模块，拖拽可调整显示顺序。
        </p>
      </div>

      <!-- Section: 指标卡片 -->
      <div class="space-y-0 px-6 pt-3">
        <p class="text-[13px] font-semibold text-muted-foreground">指标卡片</p>

        <div
          class="flex items-center justify-between border-b border-border py-3"
        >
          <div class="flex items-center gap-2.5">
            <Cpu class="h-4 w-4 text-muted-foreground" />
            <span class="text-sm font-medium text-foreground">CPU 使用率</span>
          </div>
          <Switch v-model:checked="config.metrics.cpu" />
        </div>

        <div
          class="flex items-center justify-between border-b border-border py-3"
        >
          <div class="flex items-center gap-2.5">
            <MemoryStick class="h-4 w-4 text-muted-foreground" />
            <span class="text-sm font-medium text-foreground">内存使用</span>
          </div>
          <Switch v-model:checked="config.metrics.memory" />
        </div>

        <div
          class="flex items-center justify-between border-b border-border py-3"
        >
          <div class="flex items-center gap-2.5">
            <HardDrive class="h-4 w-4 text-muted-foreground" />
            <span class="text-sm font-medium text-foreground">磁盘使用</span>
          </div>
          <Switch v-model:checked="config.metrics.disk" />
        </div>

        <div class="flex items-center justify-between py-3">
          <div class="flex items-center gap-2.5">
            <Timer class="h-4 w-4 text-muted-foreground" />
            <span class="text-sm font-medium text-foreground">运行时间</span>
          </div>
          <Switch v-model:checked="config.metrics.uptime" />
        </div>
      </div>

      <!-- Section: 详情面板 -->
      <div class="space-y-0 px-6 pt-3">
        <p class="text-[13px] font-semibold text-muted-foreground">详情面板</p>

        <div
          class="flex items-center justify-between border-b border-border py-3"
        >
          <div class="flex items-center gap-2.5">
            <Monitor class="h-4 w-4 text-muted-foreground" />
            <span class="text-sm font-medium text-foreground">系统信息</span>
          </div>
          <Switch v-model:checked="config.panels.systemInfo" />
        </div>

        <div
          class="flex items-center justify-between border-b border-border py-3"
        >
          <div class="flex items-center gap-2.5">
            <Database class="h-4 w-4 text-muted-foreground" />
            <span class="text-sm font-medium text-foreground">存储详情</span>
          </div>
          <Switch v-model:checked="config.panels.storage" />
        </div>

        <div class="flex items-center justify-between py-3">
          <div class="flex items-center gap-2.5">
            <Wifi class="h-4 w-4 text-muted-foreground" />
            <span class="text-sm font-medium text-foreground">网络状态</span>
          </div>
          <Switch v-model:checked="config.panels.network" />
        </div>
      </div>

      <!-- Section: 刷新设置 -->
      <div class="space-y-0 px-6 pt-3">
        <p class="text-[13px] font-semibold text-muted-foreground">刷新设置</p>

        <div
          class="flex items-center justify-between border-b border-border py-3"
        >
          <div class="flex items-center gap-2.5">
            <RefreshCw class="h-4 w-4 text-muted-foreground" />
            <span class="text-sm font-medium text-foreground">自动刷新</span>
          </div>
          <Switch v-model:checked="config.refresh.autoRefresh" />
        </div>

        <div class="flex items-center justify-between py-3">
          <div class="flex items-center gap-2.5">
            <Timer class="h-4 w-4 text-muted-foreground" />
            <span class="text-sm font-medium text-foreground">刷新间隔</span>
          </div>
          <div class="relative" data-interval-dropdown>
            <button
              class="flex items-center gap-1 rounded-md bg-secondary px-3 py-1 text-[13px] font-medium text-secondary-foreground focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-ring"
              aria-haspopup="listbox"
              :aria-expanded="showIntervalDropdown"
              @click="showIntervalDropdown = !showIntervalDropdown"
            >
              {{ config.refresh.interval }} 秒
              <ChevronDown class="h-3.5 w-3.5 text-muted-foreground" />
            </button>
            <div
              v-if="showIntervalDropdown"
              role="listbox"
              :aria-activedescendant="`interval-${config.refresh.interval}`"
              class="absolute right-0 top-full z-10 mt-1 rounded-md border border-border bg-popover py-1 shadow-lg"
            >
              <button
                v-for="iv in intervals"
                :id="`interval-${iv}`"
                :key="iv"
                role="option"
                :aria-selected="iv === config.refresh.interval"
                class="block w-full px-4 py-1.5 text-left text-[13px] hover:bg-accent focus-visible:bg-accent focus-visible:outline-none"
                :class="
                  iv === config.refresh.interval
                    ? 'text-foreground'
                    : 'text-muted-foreground'
                "
                @click="selectInterval(iv)"
              >
                {{ iv }} 秒
              </button>
            </div>
          </div>
        </div>
      </div>

      <!-- Footer -->
      <div
        class="flex items-center justify-end gap-3 border-t border-border px-6 py-[18px]"
      >
        <Button variant="outline" size="sm" @click="resetDefaults">
          恢复默认
        </Button>
        <Button size="sm" @click="save"> 保存设置 </Button>
      </div>
    </DialogContent>
  </Dialog>
</template>
