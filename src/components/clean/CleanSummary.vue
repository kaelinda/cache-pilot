<script setup lang="ts">
import { useScanStore } from "@/stores/scan";
import { useCleanStore } from "@/stores/clean";
import { useFormatSize } from "@/composables";
import { Button } from "@/components/ui/button";
import { CircleCheckBig, RotateCw, ArrowLeft } from "lucide-vue-next";

defineProps<{ scene: string }>();
const scan = useScanStore();
const clean = useCleanStore();
const { formatSize } = useFormatSize();

function handleRescan() {
  clean.reset();
  scan.reset();
}

function handleBack() {
  clean.reset();
  scan.phase = "idle";
}
</script>

<template>
  <div class="flex flex-1 flex-col items-center justify-center gap-8">
    <!-- Icon -->
    <div class="flex h-[88px] w-[88px] items-center justify-center rounded-full bg-emerald-500/10">
      <CircleCheckBig class="h-11 w-11 text-emerald-500" />
    </div>

    <!-- Title -->
    <div class="space-y-2 text-center">
      <h2 class="text-2xl font-bold text-foreground">清理完成</h2>
      <p class="text-sm text-muted-foreground">已成功释放磁盘空间，您的系统更加轻快</p>
    </div>

    <!-- Freed Size -->
    <div v-if="clean.result" class="space-y-1 text-center">
      <p class="font-mono text-5xl font-bold text-emerald-500">
        {{ formatSize(clean.result.cleanedSize) }}
      </p>
      <p class="text-[13px] text-muted-foreground">磁盘空间已释放</p>
    </div>

    <!-- Stats Row -->
    <div v-if="clean.result" class="grid w-full max-w-[480px] grid-cols-3 divide-x divide-border rounded-[10px] border border-border bg-card">
      <div class="flex flex-col items-center gap-1 py-5">
        <span class="font-mono text-[22px] font-bold text-foreground">{{ clean.result.cleanedFiles }}</span>
        <span class="text-[11px] font-medium text-muted-foreground">已清理文件</span>
      </div>
      <div class="flex flex-col items-center gap-1 py-5">
        <span class="font-mono text-[22px] font-bold text-foreground">{{ (clean.result.duration / 1000).toFixed(1) }}s</span>
        <span class="text-[11px] font-medium text-muted-foreground">清理耗时</span>
      </div>
      <div class="flex flex-col items-center gap-1 py-5">
        <span class="font-mono text-[22px] font-bold" :class="clean.result.failedFiles > 0 ? 'text-red-500' : 'text-emerald-500'">
          {{ clean.result.failedFiles }}
        </span>
        <span class="text-[11px] font-medium text-muted-foreground">清理失败</span>
      </div>
    </div>

    <!-- Action Buttons -->
    <div class="flex items-center gap-3">
      <Button variant="outline" size="sm" class="gap-1.5" @click="handleBack">
        <ArrowLeft class="h-4 w-4" />
        返回概览
      </Button>
      <Button size="sm" class="gap-1.5" @click="handleRescan">
        <RotateCw class="h-4 w-4" />
        重新扫描
      </Button>
    </div>
  </div>
</template>
