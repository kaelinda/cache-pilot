<script setup lang="ts">
import { useCleanStore } from "@/stores/clean";
import { useFormatSize } from "@/composables";
import { Card, CardContent } from "@/components/ui/card";
import { Progress } from "@/components/ui/progress";
import { Loader2 } from "lucide-vue-next";

const clean = useCleanStore();
const { formatSize } = useFormatSize();
</script>

<template>
  <Card>
    <CardContent class="pt-6">
      <div class="flex items-center gap-3 mb-4">
        <Loader2 class="h-5 w-5 animate-spin text-primary" />
        <span class="text-sm font-medium">正在清理...</span>
      </div>

      <Progress
        :model-value="clean.progress?.progress ?? 0"
        class="h-2 mb-4"
      />

      <div v-if="clean.progress" class="space-y-2 text-sm text-muted-foreground">
        <div class="flex justify-between">
          <span>进度</span>
          <span>{{ clean.progress.cleanedFiles }} / {{ clean.progress.totalFiles }} 文件</span>
        </div>
        <div class="flex justify-between">
          <span>已清理</span>
          <span>{{ formatSize(clean.progress.cleanedSize) }}</span>
        </div>
        <div class="truncate mt-2">
          <span class="text-xs font-mono opacity-60">{{ clean.progress.currentFile }}</span>
        </div>
      </div>
    </CardContent>
  </Card>
</template>
