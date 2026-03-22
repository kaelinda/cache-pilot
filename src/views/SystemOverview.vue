<script setup lang="ts">
import { useSystemMonitor, useFormatSize } from "@/composables";
import { computed, ref, onMounted } from "vue";
import {
  LayoutDashboard,
  Cpu,
  MemoryStick,
  HardDrive,
  Clock,
  Monitor,
  Wifi,
  Settings,
  RefreshCw,
} from "lucide-vue-next";
import OverviewSettingsDialog from "@/components/dashboard/OverviewSettingsDialog.vue";
import type { OverviewConfig } from "@/components/dashboard/OverviewSettingsDialog.vue";

const { systemInfo, loading, refresh } = useSystemMonitor();
const { formatSize } = useFormatSize();

const settingsOpen = ref(false);
const overviewConfig = ref<OverviewConfig>({
  metrics: { cpu: true, memory: true, disk: true, uptime: true },
  panels: { systemInfo: true, storage: true, network: true },
  refresh: { autoRefresh: true, interval: 30 },
});

onMounted(() => {
  const saved = localStorage.getItem("overview-config");
  if (saved) {
    try {
      overviewConfig.value = JSON.parse(saved);
    } catch { /* use defaults */ }
  }
});

function onSettingsSave(cfg: OverviewConfig) {
  overviewConfig.value = cfg;
}

const now = computed(() => {
  const d = new Date();
  const pad = (n: number) => String(n).padStart(2, "0");
  return `${d.getFullYear()}-${pad(d.getMonth() + 1)}-${pad(d.getDate())} ${pad(d.getHours())}:${pad(d.getMinutes())}`;
});

const uptime = computed(() => {
  if (!systemInfo.value) return "";
  const s = systemInfo.value.uptime;
  const d = Math.floor(s / 86400);
  const h = Math.floor((s % 86400) / 3600);
  if (d > 0) return `${d}天 ${h}小时`;
  const m = Math.floor((s % 3600) / 60);
  return h > 0 ? `${h}小时 ${m}分钟` : `${m}分钟`;
});

const uptimeLastRestart = computed(() => {
  if (!systemInfo.value) return "";
  const now = Date.now();
  const restartTime = new Date(now - systemInfo.value.uptime * 1000);
  return `上次重启: ${restartTime.getMonth() + 1}月${restartTime.getDate()}日`;
});

const cpuPercent = computed(() => systemInfo.value?.cpu.usage ?? 0);
const memUsed = computed(() => {
  if (!systemInfo.value) return "0";
  const gb = systemInfo.value.memory.used / (1024 * 1024 * 1024);
  return gb.toFixed(1);
});
const memTotal = computed(() => {
  if (!systemInfo.value) return "0";
  const gb = systemInfo.value.memory.total / (1024 * 1024 * 1024);
  return Math.round(gb).toString();
});
const memPercent = computed(() => systemInfo.value?.memory.usagePercent ?? 0);

const mainDisk = computed(() => systemInfo.value?.disks?.[0] ?? null);
const diskAvailableStr = computed(() => {
  if (!mainDisk.value) return "0 GB";
  return formatSize(mainDisk.value.available);
});
const diskTotalStr = computed(() => {
  if (!mainDisk.value) return "0 GB";
  return formatSize(mainDisk.value.total);
});
const diskPercent = computed(() => mainDisk.value?.usagePercent ?? 0);

// System info rows
const leftRows = computed(() => {
  if (!systemInfo.value) return [];
  const s = systemInfo.value;
  return [
    { label: "电脑名称", value: s.hostname || "Mac" },
    { label: "处理器", value: s.cpu.name || "未知" },
    { label: "图形卡", value: "-" },
    { label: "启动磁盘", value: mainDisk.value?.name || "Macintosh HD" },
    { label: "运行时间", value: uptimeFull.value },
  ];
});

const uptimeFull = computed(() => {
  if (!systemInfo.value) return "";
  const s = systemInfo.value.uptime;
  const d = Math.floor(s / 86400);
  const h = Math.floor((s % 86400) / 3600);
  const m = Math.floor((s % 3600) / 60);
  const parts = [];
  if (d > 0) parts.push(`${d}天`);
  if (h > 0) parts.push(`${h}小时`);
  parts.push(`${m}分`);
  return parts.join(" ");
});

const rightRows = computed(() => {
  if (!systemInfo.value) return [];
  const s = systemInfo.value;
  return [
    { label: "操作系统", value: `${s.osName} ${s.osVersion}` },
    { label: "内存", value: `${memTotal.value} GB 统一内存` },
    { label: "CPU 核心", value: `${s.cpu.cores} 核 @ ${(s.cpu.frequency / 1000).toFixed(1)} GHz` },
    {
      label: "存储空间",
      value: mainDisk.value
        ? `${formatSize(mainDisk.value.total)} (已用 ${formatSize(mainDisk.value.used)})`
        : "-",
    },
    { label: "内核版本", value: s.kernelVersion || "-" },
  ];
});

// Network rows
const networkRows = computed(() => {
  if (!systemInfo.value) return [];
  const nets = systemInfo.value.networks;
  const speed = systemInfo.value.networkSpeed;
  if (nets.length === 0 && !speed) return [];
  return [
    { label: "网络接口", value: nets[0]?.interface ?? "-", color: "" },
    {
      label: "下载速度",
      value: `${formatSize(speed?.download ?? 0)} ↓`,
      color: "text-green-500",
    },
    {
      label: "上传速度",
      value: `${formatSize(speed?.upload ?? 0)} ↑`,
      color: "text-foreground",
    },
  ];
});

function diskBarColor(percent: number) {
  if (percent > 80) return "bg-red-500";
  if (percent > 60) return "bg-orange-500";
  return "bg-foreground";
}
</script>

<template>
  <div class="h-full">
  <div v-if="loading && !systemInfo" class="flex h-full items-center justify-center">
    <p class="text-muted-foreground">正在获取系统信息...</p>
  </div>

  <div v-else-if="systemInfo" class="flex h-full flex-col">
    <!-- Header Bar -->
    <div
      class="flex items-center justify-between border-b border-border px-9 py-5"
    >
      <div class="flex items-center gap-4">
        <div
          class="flex h-[42px] w-[42px] items-center justify-center rounded-xl bg-muted"
        >
          <LayoutDashboard class="h-[22px] w-[22px] text-foreground" />
        </div>
        <div class="space-y-1">
          <div class="flex items-center gap-2.5">
            <h1 class="text-xl font-semibold text-foreground">系统概览</h1>
            <span
              class="inline-flex items-center gap-[5px] rounded-full border border-green-500/20 bg-green-500/[0.07] px-2.5 py-[3px]"
            >
              <span class="h-1.5 w-1.5 rounded-full bg-green-500" />
              <span class="font-mono text-[11px] font-medium text-green-500"
                >运行正常</span
              >
            </span>
          </div>
          <p
            class="font-mono text-xs tracking-wide text-muted-foreground"
          >
            实时系统状态监控
          </p>
        </div>
      </div>
      <div class="flex items-center gap-3">
        <button
          class="flex h-9 w-9 items-center justify-center rounded-md border border-border text-muted-foreground transition-colors hover:bg-accent hover:text-foreground focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-ring"
          aria-label="概览页设置"
          @click="settingsOpen = true"
        >
          <Settings class="h-4 w-4" />
        </button>
        <button
          class="flex h-9 w-9 items-center justify-center rounded-md border border-border text-muted-foreground transition-colors hover:bg-accent hover:text-foreground focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-ring"
          aria-label="刷新系统信息"
          @click="refresh"
        >
          <RefreshCw class="h-4 w-4" />
        </button>
        <span class="font-mono text-[13px] text-muted-foreground">{{
          now
        }}</span>
      </div>
    </div>

    <!-- Scrollable Content -->
    <div class="flex-1 space-y-6 overflow-y-auto px-9 pb-7">

    <!-- 4 Metric Cards -->
    <div class="grid grid-cols-2 gap-5 pt-5 xl:grid-cols-4">
      <!-- CPU -->
      <div
        v-if="overviewConfig.metrics.cpu"
        class="rounded-[14px] border border-border bg-card p-5 shadow-sm"
      >
        <div class="flex items-center justify-between">
          <div class="flex h-7 w-7 items-center justify-center rounded-lg bg-sky-500/10">
            <Cpu class="h-4 w-4 text-sky-400" />
          </div>
          <span class="font-mono text-xs font-medium text-muted-foreground"
            >CPU 使用率</span
          >
        </div>
        <div class="mt-2 font-mono text-[28px] font-bold text-foreground">
          {{ cpuPercent.toFixed(0) }}%
        </div>
        <p class="mt-1 font-mono text-[11px] text-muted-foreground">
          {{ systemInfo.cpu.name || "未知" }}
        </p>
        <div class="mt-2 h-1 w-full overflow-hidden rounded-sm bg-muted">
          <div
            class="h-full w-full origin-left rounded-sm bg-sky-400 transition-transform"
            :style="{ transform: `scaleX(${cpuPercent / 100})` }"
          />
        </div>
      </div>

      <!-- Memory -->
      <div
        v-if="overviewConfig.metrics.memory"
        class="rounded-[14px] border border-border bg-card p-5 shadow-sm"
      >
        <div class="flex items-center justify-between">
          <div class="flex h-7 w-7 items-center justify-center rounded-lg bg-violet-500/10">
            <MemoryStick class="h-4 w-4 text-violet-400" />
          </div>
          <span class="font-mono text-xs font-medium text-muted-foreground"
            >内存使用</span
          >
        </div>
        <div class="mt-2 font-mono text-[28px] font-bold text-foreground">
          {{ memUsed }} GB
        </div>
        <p class="mt-1 font-mono text-[11px] text-muted-foreground">
          / {{ memTotal }} GB
        </p>
        <div class="mt-2 h-1 w-full overflow-hidden rounded-sm bg-muted">
          <div
            class="h-full w-full origin-left rounded-sm bg-violet-400 transition-transform"
            :style="{ transform: `scaleX(${memPercent / 100})` }"
          />
        </div>
      </div>

      <!-- Disk -->
      <div
        v-if="overviewConfig.metrics.disk"
        class="rounded-[14px] border border-border bg-card p-5 shadow-sm"
      >
        <div class="flex items-center justify-between">
          <div class="flex h-7 w-7 items-center justify-center rounded-lg bg-emerald-500/10">
            <HardDrive class="h-4 w-4 text-emerald-400" />
          </div>
          <span class="font-mono text-xs font-medium text-muted-foreground"
            >磁盘使用</span
          >
        </div>
        <div class="mt-2 font-mono text-[28px] font-bold text-foreground">
          {{ diskAvailableStr }}
        </div>
        <p class="mt-1 font-mono text-[11px] text-muted-foreground">
          / {{ diskTotalStr }}
        </p>
        <div class="mt-2 h-1 w-full overflow-hidden rounded-sm bg-muted">
          <div
            class="h-full w-full origin-left rounded-sm bg-emerald-400 transition-transform"
            :style="{ transform: `scaleX(${diskPercent / 100})` }"
          />
        </div>
      </div>

      <!-- Uptime -->
      <div
        v-if="overviewConfig.metrics.uptime"
        class="rounded-[14px] border border-border bg-card p-5 shadow-sm"
      >
        <div class="flex items-center justify-between">
          <div class="flex h-7 w-7 items-center justify-center rounded-lg bg-amber-500/10">
            <Clock class="h-4 w-4 text-amber-400" />
          </div>
          <span class="font-mono text-xs font-medium text-muted-foreground"
            >运行时间</span
          >
        </div>
        <div class="mt-2 font-mono text-[28px] font-bold text-foreground">
          {{ uptime }}
        </div>
        <p class="mt-1 font-mono text-[11px] text-muted-foreground">
          {{ uptimeLastRestart }}
        </p>
      </div>
    </div>

    <!-- Bottom Section: System Info + (Storage & Network) -->
      <!-- System Info Card -->
      <div
        v-if="overviewConfig.panels.systemInfo"
        class="overflow-hidden rounded-[14px] border border-border bg-card shadow-sm"
      >
        <div
          class="flex items-center gap-2.5 border-b border-border px-5 py-4"
        >
          <Monitor class="h-[18px] w-[18px] text-foreground" />
          <span class="text-[15px] font-semibold text-card-foreground"
            >系统信息</span
          >
        </div>
        <div class="flex p-5">
          <!-- Left Column -->
          <div
            class="flex-1 space-y-0 border-r border-border pr-5"
          >
            <div
              v-for="(row, i) in leftRows"
              :key="'l' + i"
              class="flex items-center gap-4 py-2.5"
              :class="i < leftRows.length - 1 ? 'border-b border-border' : ''"
            >
              <span
                class="w-[120px] shrink-0 text-[13px] text-muted-foreground"
                >{{ row.label }}</span
              >
              <span class="font-mono text-[13px] text-card-foreground">{{
                row.value
              }}</span>
            </div>
          </div>
          <!-- Right Column -->
          <div class="flex-1 space-y-0 pl-5">
            <div
              v-for="(row, i) in rightRows"
              :key="'r' + i"
              class="flex items-center gap-4 py-2.5"
              :class="
                i < rightRows.length - 1 ? 'border-b border-border' : ''
              "
            >
              <span
                class="w-[120px] shrink-0 text-[13px] text-muted-foreground"
                >{{ row.label }}</span
              >
              <span class="font-mono text-[13px] text-card-foreground">{{
                row.value
              }}</span>
            </div>
          </div>
        </div>
      </div>

      <!-- Two Column: Storage + Network -->
      <div class="grid grid-cols-1 gap-5 xl:grid-cols-2">
        <!-- Storage Card -->
        <div
          v-if="overviewConfig.panels.storage"
          class="overflow-hidden rounded-[14px] border border-border bg-card shadow-sm"
        >
          <div
            class="flex items-center gap-2.5 border-b border-border px-5 py-4"
          >
            <HardDrive class="h-[18px] w-[18px] text-foreground" />
            <span class="text-[15px] font-semibold text-card-foreground"
              >磁盘存储</span
            >
          </div>
          <div class="space-y-4 p-5">
            <div
              v-for="(disk, i) in systemInfo.disks"
              :key="disk.mountPoint"
            >
              <div v-if="i > 0" class="mb-4 h-px w-full bg-border" />
              <div class="space-y-2">
                <div class="flex items-center justify-between">
                  <span class="text-[13px] font-medium text-card-foreground">{{
                    disk.name || disk.mountPoint
                  }}</span>
                  <span class="font-mono text-xs text-muted-foreground"
                    >{{ formatSize(disk.available) }} /
                    {{ formatSize(disk.total) }}</span
                  >
                </div>
                <div
                  class="h-2 w-full overflow-hidden rounded-full bg-secondary"
                >
                  <div
                    class="h-full w-full origin-left rounded-full transition-transform"
                    :class="diskBarColor(disk.usagePercent)"
                    :style="{ transform: `scaleX(${disk.usagePercent / 100})` }"
                  />
                </div>
                <div
                  class="flex items-center justify-between text-[11px] text-muted-foreground"
                >
                  <span
                    >已使用 {{ disk.usagePercent.toFixed(0) }}%</span
                  >
                  <span>可用 {{ formatSize(disk.available) }}</span>
                </div>
              </div>
            </div>
          </div>
        </div>

        <!-- Network Card -->
        <div
          v-if="overviewConfig.panels.network"
          class="overflow-hidden rounded-[14px] border border-border bg-card shadow-sm"
        >
          <div
            class="flex items-center gap-2.5 border-b border-border px-5 py-4"
          >
            <Wifi class="h-[18px] w-[18px] text-foreground" />
            <span class="text-[15px] font-semibold text-card-foreground"
              >网络状态</span
            >
            <span
              class="inline-flex items-center gap-1.5 rounded-full bg-green-600/[0.13] px-2.5 py-1"
            >
              <span class="h-2 w-2 rounded-full bg-green-500" />
              <span class="text-[11px] font-medium text-green-500"
                >已连接</span
              >
            </span>
          </div>
          <div class="p-5">
            <div
              v-for="(row, i) in networkRows"
              :key="'n' + i"
              class="flex items-center gap-4 py-2.5"
              :class="
                i < networkRows.length - 1 ? 'border-b border-border' : ''
              "
            >
              <span
                class="w-[100px] shrink-0 text-[13px] text-muted-foreground"
                >{{ row.label }}</span
              >
              <span
                class="font-mono text-[13px]"
                :class="row.color || 'text-card-foreground'"
                >{{ row.value }}</span
              >
            </div>
          </div>
        </div>
      </div>
    </div>
  </div>

  <div v-else class="flex h-full items-center justify-center">
    <p class="text-muted-foreground">无法获取系统信息</p>
  </div>

  <OverviewSettingsDialog
    v-model:open="settingsOpen"
    @save="onSettingsSave"
  />
  </div>
</template>
