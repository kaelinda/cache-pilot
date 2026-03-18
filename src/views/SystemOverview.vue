<script setup lang="ts">
import { ContentHeader } from "@/components/layout";
import { useSystemMonitor, useFormatSize } from "@/composables";
import { Card, CardContent, CardHeader, CardTitle } from "@/components/ui/card";
import { Progress } from "@/components/ui/progress";
import { Badge } from "@/components/ui/badge";
import { Cpu, MemoryStick, HardDrive, Wifi, Clock } from "lucide-vue-next";
import { computed } from "vue";

const { systemInfo, loading } = useSystemMonitor();
const { formatSize } = useFormatSize();

const uptime = computed(() => {
  if (!systemInfo.value) return "";
  const s = systemInfo.value.uptime;
  const d = Math.floor(s / 86400);
  const h = Math.floor((s % 86400) / 3600);
  const m = Math.floor((s % 3600) / 60);
  if (d > 0) return `${d}天 ${h}小时`;
  if (h > 0) return `${h}小时 ${m}分钟`;
  return `${m}分钟`;
});

function usageColor(percent: number): string {
  if (percent > 90) return "text-red-500";
  if (percent > 70) return "text-yellow-500";
  return "text-green-500";
}
</script>

<template>
  <ContentHeader title="系统概览" description="实时监控系统资源使用情况" />

  <div v-if="loading && !systemInfo" class="flex items-center justify-center py-20">
    <p class="text-muted-foreground">正在获取系统信息...</p>
  </div>

  <div v-else-if="systemInfo" class="space-y-6">
    <!-- System Info Bar -->
    <div class="flex items-center gap-4 text-sm text-muted-foreground">
      <span>{{ systemInfo.hostname }}</span>
      <Badge variant="secondary">{{ systemInfo.osName }} {{ systemInfo.osVersion }}</Badge>
      <span class="flex items-center gap-1">
        <Clock class="h-3.5 w-3.5" />
        运行 {{ uptime }}
      </span>
    </div>

    <!-- Metric Cards -->
    <div class="grid grid-cols-2 gap-4">
      <!-- CPU -->
      <Card>
        <CardHeader class="flex flex-row items-center justify-between pb-2">
          <CardTitle class="text-sm font-medium">CPU</CardTitle>
          <Cpu class="h-4 w-4 text-muted-foreground" />
        </CardHeader>
        <CardContent>
          <div class="text-2xl font-bold" :class="usageColor(systemInfo.cpu.usage)">
            {{ systemInfo.cpu.usage.toFixed(1) }}%
          </div>
          <p class="text-xs text-muted-foreground mt-1">
            {{ systemInfo.cpu.name }} · {{ systemInfo.cpu.cores }} 核
          </p>
          <Progress :model-value="systemInfo.cpu.usage" class="mt-3 h-1.5" />
        </CardContent>
      </Card>

      <!-- Memory -->
      <Card>
        <CardHeader class="flex flex-row items-center justify-between pb-2">
          <CardTitle class="text-sm font-medium">内存</CardTitle>
          <MemoryStick class="h-4 w-4 text-muted-foreground" />
        </CardHeader>
        <CardContent>
          <div class="text-2xl font-bold" :class="usageColor(systemInfo.memory.usagePercent)">
            {{ systemInfo.memory.usagePercent.toFixed(1) }}%
          </div>
          <p class="text-xs text-muted-foreground mt-1">
            {{ formatSize(systemInfo.memory.used) }} / {{ formatSize(systemInfo.memory.total) }}
          </p>
          <Progress :model-value="systemInfo.memory.usagePercent" class="mt-3 h-1.5" />
        </CardContent>
      </Card>
    </div>

    <!-- Disk List -->
    <Card>
      <CardHeader class="flex flex-row items-center justify-between pb-2">
        <CardTitle class="text-sm font-medium">磁盘存储</CardTitle>
        <HardDrive class="h-4 w-4 text-muted-foreground" />
      </CardHeader>
      <CardContent>
        <div class="space-y-4">
          <div v-for="disk in systemInfo.disks" :key="disk.mountPoint" class="space-y-2">
            <div class="flex items-center justify-between text-sm">
              <span class="font-medium">{{ disk.name || disk.mountPoint }}</span>
              <span class="text-muted-foreground">
                {{ formatSize(disk.available) }} 可用 / {{ formatSize(disk.total) }}
              </span>
            </div>
            <Progress :model-value="disk.usagePercent" class="h-2" />
            <div class="flex items-center justify-between text-xs text-muted-foreground">
              <span>{{ disk.fileSystem }}</span>
              <span :class="usageColor(disk.usagePercent)">
                {{ disk.usagePercent.toFixed(1) }}% 已使用
              </span>
            </div>
          </div>
        </div>
      </CardContent>
    </Card>

    <!-- Network -->
    <Card>
      <CardHeader class="flex flex-row items-center justify-between pb-2">
        <CardTitle class="text-sm font-medium">网络接口</CardTitle>
        <Wifi class="h-4 w-4 text-muted-foreground" />
      </CardHeader>
      <CardContent>
        <div class="space-y-3">
          <div v-for="net in systemInfo.networks" :key="net.interface" class="flex items-center justify-between text-sm">
            <span class="font-medium">{{ net.interface }}</span>
            <div class="flex gap-4 text-muted-foreground">
              <span>↑ {{ formatSize(net.transmitted) }}</span>
              <span>↓ {{ formatSize(net.received) }}</span>
            </div>
          </div>
        </div>
      </CardContent>
    </Card>
  </div>

  <div v-else class="flex items-center justify-center py-20">
    <p class="text-muted-foreground">无法获取系统信息</p>
  </div>
</template>
