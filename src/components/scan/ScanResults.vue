<script setup lang="ts">
import { useScanStore } from "@/stores/scan";
import { useCleanStore } from "@/stores/clean";
import { useFormatSize } from "@/composables";
import { Card, CardContent, CardHeader, CardTitle } from "@/components/ui/card";
import { Button } from "@/components/ui/button";
import { Checkbox } from "@/components/ui/checkbox";
import { Separator } from "@/components/ui/separator";
import { ScrollArea } from "@/components/ui/scroll-area";
import { invoke } from "@tauri-apps/api/core";
import { Trash2, RotateCcw, Shield, Scale, Zap, FolderOpen } from "lucide-vue-next";
import type { CleanMode } from "@/types";

defineProps<{ scene: string }>();
const scan = useScanStore();
const clean = useCleanStore();
const { formatSize } = useFormatSize();

const modeLabels: Record<CleanMode, { label: string; icon: typeof Shield }> = {
  safe: { label: "安全", icon: Shield },
  balanced: { label: "平衡", icon: Scale },
  deep: { label: "深度", icon: Zap },
};


async function showInFinder(path: string) {
  try {
    await invoke("show_in_finder", { path });
  } catch (e) {
    console.error("Show in Finder failed:", e);
  }
}

function handleClean() {
  const selectedPaths = scan.filteredGroups
    .flatMap((g) => g.rules.filter((r) => r.checked).map((r) => r.path));
  if (selectedPaths.length === 0) return;
  scan.phase = "cleaning";
  clean.startClean(selectedPaths, true);
}
</script>

<template>
  <div class="space-y-4">
    <!-- Stats Bar -->
    <div class="flex items-center justify-between">
      <div class="flex items-center gap-4 text-sm">
        <span class="text-muted-foreground">
          发现 <span class="font-medium text-foreground">{{ formatSize(scan.filteredTotalSize) }}</span> 可清理
        </span>
        <span class="text-muted-foreground">
          已选 <span class="font-medium text-foreground">{{ formatSize(scan.selectedSize) }}</span>
        </span>
      </div>
      <div class="flex items-center gap-2">
        <!-- Mode Tabs -->
        <div class="flex rounded-md border border-border">
          <button
            v-for="(meta, mode) in modeLabels"
            :key="mode"
            class="px-3 py-1.5 text-xs transition-colors first:rounded-l-md last:rounded-r-md"
            :class="scan.activeMode === mode
              ? 'bg-primary text-primary-foreground'
              : 'text-muted-foreground hover:text-foreground'"
            @click="scan.setMode(mode)"
          >
            {{ meta.label }}
          </button>
        </div>
        <Button variant="ghost" size="sm" class="gap-1" @click="scan.reset()">
          <RotateCcw class="h-3.5 w-3.5" />
          重新扫描
        </Button>
        <Button size="sm" class="gap-1" :disabled="scan.selectedSize === 0" @click="handleClean">
          <Trash2 class="h-3.5 w-3.5" />
          清理选中
        </Button>
      </div>
    </div>

    <!-- Rule Groups -->
    <ScrollArea class="h-[calc(100vh-280px)]">
      <div class="space-y-3 pr-4">
        <Card v-for="group in scan.filteredGroups" :key="group.id">
          <CardHeader class="pb-3">
            <div class="flex items-center justify-between">
              <div class="flex items-center gap-3">
                <Checkbox
                  :model-value="group.rules.every((r) => r.checked)"
                  @update:model-value="scan.toggleGroup(group.id)"
                />
                <FolderOpen class="h-4 w-4 text-muted-foreground" />
                <CardTitle class="text-sm">{{ group.name }}</CardTitle>
              </div>
              <span class="text-sm font-medium">
                {{ formatSize(group.rules.reduce((s, r) => s + r.size, 0)) }}
              </span>
            </div>
            <p class="text-xs text-muted-foreground ml-10">{{ group.description }}</p>
          </CardHeader>
          <Separator />
          <CardContent class="pt-3">
            <div class="space-y-2">
              <div
                v-for="rule in group.rules"
                :key="rule.id"
                class="flex items-center justify-between py-1.5 pl-6"
              >
                <div class="flex items-center gap-3">
                  <Checkbox
                    :model-value="rule.checked"
                    @update:model-value="scan.toggleRule(group.id, rule.id)"
                  />
                  <span class="text-sm">{{ rule.name }}</span>
                  <span
                    v-if="rule.safetyLevel !== 'safe'"
                    class="flex items-center gap-1 text-[11px]"
                    :class="rule.safetyLevel === 'deep' ? 'text-red-500' : 'text-amber-500'"
                  >
                    <span
                      class="h-1.5 w-1.5 rounded-full"
                      :class="rule.safetyLevel === 'deep' ? 'bg-red-500' : 'bg-amber-500'"
                    />
                    {{ rule.safetyLevel === "deep" ? "高风险" : "需确认" }}
                  </span>
                </div>
                <div class="flex items-center gap-4 text-xs text-muted-foreground">
                  <span>{{ rule.fileCount }} 文件</span>
                  <span class="font-medium text-foreground">{{ formatSize(rule.size) }}</span>
                  <button
                    class="rounded p-1 text-muted-foreground/60 transition-colors hover:bg-muted hover:text-foreground"
                    title="在 Finder 中显示"
                    @click.stop="showInFinder(rule.path)"
                  >
                    <FolderOpen class="h-3.5 w-3.5" />
                  </button>
                </div>
              </div>
            </div>
          </CardContent>
        </Card>
      </div>
    </ScrollArea>
  </div>
</template>
