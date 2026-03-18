<script setup lang="ts">
import { useScanStore } from "@/stores/scan";
import { useFormatSize } from "@/composables";
import { Card, CardContent } from "@/components/ui/card";
import { Button } from "@/components/ui/button";
import { Progress } from "@/components/ui/progress";
import { Loader2, X } from "lucide-vue-next";

const scan = useScanStore();
const { formatSize } = useFormatSize();
</script>

<template>
  <Card>
    <CardContent class="pt-6">
      <div class="flex items-center gap-3 mb-4">
        <Loader2 class="h-5 w-5 animate-spin text-primary" />
        <span class="text-sm font-medium">正在扫描...</span>
      </div>

      <Progress
        :model-value="scan.progress?.progress ?? 0"
        class="h-2 mb-4"
      />

      <div v-if="scan.progress" class="space-y-2 text-sm text-muted-foreground">
        <div class="flex justify-between">
          <span>阶段</span>
          <span>{{ scan.progress.phase }}</span>
        </div>
        <div class="flex justify-between">
          <span>已扫描</span>
          <span>{{ scan.progress.scannedItems }} 项</span>
        </div>
        <div class="flex justify-between">
          <span>发现大小</span>
          <span>{{ formatSize(scan.progress.totalSize) }}</span>
        </div>
        <div class="flex justify-between">
          <span>规则组</span>
          <span>{{ scan.progress.groupsFound }} 个</span>
        </div>
        <div class="truncate mt-2">
          <span class="text-xs font-mono opacity-60">{{ scan.progress.currentPath }}</span>
        </div>
      </div>

      <div class="flex justify-end mt-4">
        <Button variant="ghost" size="sm" class="gap-1" @click="scan.cancelScan()">
          <X class="h-3.5 w-3.5" />
          取消
        </Button>
      </div>
    </CardContent>
  </Card>
</template>
