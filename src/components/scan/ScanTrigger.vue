<script setup lang="ts">
import { useScanStore } from "@/stores/scan";
import { Button } from "@/components/ui/button";
import { Card, CardContent } from "@/components/ui/card";
import { Search, Shield, Scale, Zap } from "lucide-vue-next";
import type { CleanMode } from "@/types";

const props = defineProps<{ scene: string }>();
const scan = useScanStore();

const modes: { id: CleanMode; label: string; desc: string; icon: typeof Shield }[] = [
  { id: "safe", label: "安全模式", desc: "仅清理确认安全的缓存文件", icon: Shield },
  { id: "balanced", label: "平衡模式", desc: "清理大部分缓存，保留重要数据", icon: Scale },
  { id: "deep", label: "深度模式", desc: "最大化释放空间，可能需要重新下载", icon: Zap },
];

function handleScan() {
  scan.startScan(props.scene);
}
</script>

<template>
  <div class="space-y-6">
    <!-- Mode Selector -->
    <div class="grid grid-cols-1 gap-4 sm:grid-cols-3">
      <Card
        v-for="mode in modes"
        :key="mode.id"
        class="cursor-pointer transition-colors"
        :class="scan.activeMode === mode.id ? 'border-primary' : 'hover:border-muted-foreground/50'"
        @click="scan.setMode(mode.id)"
      >
        <CardContent class="flex flex-col items-center gap-3 pt-6 text-center">
          <component
            :is="mode.icon"
            class="h-8 w-8"
            :class="scan.activeMode === mode.id ? 'text-primary' : 'text-muted-foreground'"
          />
          <div>
            <p class="text-sm font-medium">{{ mode.label }}</p>
            <p class="text-xs text-muted-foreground mt-1">{{ mode.desc }}</p>
          </div>
        </CardContent>
      </Card>
    </div>

    <!-- Scan Button -->
    <div class="flex justify-center">
      <Button size="lg" class="gap-2 px-8" @click="handleScan">
        <Search class="h-4 w-4" />
        开始扫描
      </Button>
    </div>
  </div>
</template>
