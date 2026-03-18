<script setup lang="ts">
import { useScanStore } from "@/stores/scan";
import { useCleanStore } from "@/stores/clean";
import { useFormatSize } from "@/composables";
import { Card, CardContent } from "@/components/ui/card";
import { Button } from "@/components/ui/button";
import { CheckCircle, RotateCcw } from "lucide-vue-next";

defineProps<{ scene: string }>();
const scan = useScanStore();
const clean = useCleanStore();
const { formatSize } = useFormatSize();

function handleRescan() {
  clean.reset();
  scan.reset();
}
</script>

<template>
  <Card>
    <CardContent class="flex flex-col items-center gap-4 py-12">
      <CheckCircle class="h-12 w-12 text-green-500" />
      <h3 class="text-lg font-semibold">清理完成</h3>

      <div v-if="clean.result" class="space-y-1 text-center text-sm text-muted-foreground">
        <p>
          已释放 <span class="font-medium text-foreground">{{ formatSize(clean.result.cleanedSize) }}</span> 空间
        </p>
        <p>清理 {{ clean.result.cleanedFiles }} 个文件，耗时 {{ (clean.result.duration / 1000).toFixed(1) }}s</p>
        <p v-if="clean.result.failedFiles > 0" class="text-yellow-500">
          {{ clean.result.failedFiles }} 个文件清理失败
        </p>
      </div>

      <Button class="mt-4 gap-2" @click="handleRescan">
        <RotateCcw class="h-4 w-4" />
        重新扫描
      </Button>
    </CardContent>
  </Card>
</template>
