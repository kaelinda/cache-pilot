<script setup lang="ts">
import { ref } from "vue";
import { useScanStore } from "@/stores/scan";
import { useFormatSize, useFileActions, useSubdirs } from "@/composables";
import { Card, CardContent, CardHeader, CardTitle } from "@/components/ui/card";
import { Button } from "@/components/ui/button";
import { Checkbox } from "@/components/ui/checkbox";
import { Separator } from "@/components/ui/separator";
import { ScrollArea } from "@/components/ui/scroll-area";
import {
  Trash2,
  RotateCcw,
  Shield,
  Scale,
  Zap,
  FolderOpen,
  ChevronRight,
  Loader2,
  Folder,
} from "lucide-vue-next";
import type { CleanMode, SubDir } from "@/types";

defineProps<{ scene: string }>();
const scan = useScanStore();
const { formatSize } = useFormatSize();
const { showInFinder, handleClean } = useFileActions();
const { loading, getSubdirs } = useSubdirs();

const modeLabels: Record<CleanMode, { label: string; icon: typeof Shield }> = {
  safe: { label: "安全", icon: Shield },
  balanced: { label: "平衡", icon: Scale },
  deep: { label: "深度", icon: Zap },
};

// 子目录展开状态
const expandedRules = ref(new Set<string>());
const subdirsData = ref(new Map<string, SubDir[]>());

async function toggleSubdirs(ruleId: string, rulePath: string) {
  if (expandedRules.value.has(ruleId)) {
    expandedRules.value.delete(ruleId);
    return;
  }

  expandedRules.value.add(ruleId);

  // 已有数据则不重复请求
  if (subdirsData.value.has(ruleId)) return;

  const subdirs = await getSubdirs(ruleId, rulePath);
  subdirsData.value.set(ruleId, subdirs);
}

function formatTime(timestamp: number): string {
  return new Date(timestamp * 1000).toLocaleDateString("zh-CN");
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
            class="px-3 py-1.5 text-xs transition-colors first:rounded-l-md last:rounded-r-md focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-ring"
            :class="scan.activeMode === mode
              ? 'bg-primary text-primary-foreground'
              : 'text-muted-foreground hover:text-foreground'"
            :aria-pressed="scan.activeMode === mode"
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
    <ScrollArea class="max-h-[clamp(300px,calc(100vh-320px),800px)]">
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
                class="py-1.5 pl-6"
              >
                <div class="flex items-center justify-between">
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

                <!-- 子目录展开区域 -->
                <div v-if="rule.subdirCount > 0" class="ml-9 mt-1">
                  <button
                    class="flex items-center gap-1 text-xs text-muted-foreground hover:text-foreground transition-colors"
                    @click="toggleSubdirs(rule.id, rule.path)"
                  >
                    <ChevronRight
                      class="h-3 w-3 transition-transform duration-200"
                      :class="{ 'rotate-90': expandedRules.has(rule.id) }"
                    />
                    {{ rule.subdirCount }} 个子目录
                  </button>

                  <!-- 展开的子目录列表 -->
                  <div
                    v-if="expandedRules.has(rule.id)"
                    class="mt-2 space-y-1 border-l-2 border-border pl-3"
                  >
                    <!-- 加载状态 -->
                    <div
                      v-if="loading && !subdirsData.get(rule.id)"
                      class="flex items-center gap-2 py-2 text-xs text-muted-foreground"
                    >
                      <Loader2 class="h-3 w-3 animate-spin" />
                      正在计算子目录大小...
                    </div>

                    <!-- 子目录列表 -->
                    <div
                      v-else-if="subdirsData.get(rule.id)?.length"
                      class="space-y-1"
                    >
                      <div
                        v-for="subdir in subdirsData.get(rule.id)"
                        :key="subdir.path"
                        class="flex items-center justify-between py-1.5 px-2 rounded hover:bg-muted/50 group"
                      >
                        <div class="flex items-center gap-2 text-xs min-w-0">
                          <Folder class="h-3 w-3 text-muted-foreground flex-shrink-0" />
                          <span class="truncate" :title="subdir.name">{{ subdir.name }}</span>
                        </div>
                        <div class="flex items-center gap-3 text-xs text-muted-foreground flex-shrink-0">
                          <span>{{ formatTime(subdir.modifiedAt) }}</span>
                          <span>{{ subdir.fileCount }} 文件</span>
                          <span class="font-medium text-foreground">{{ formatSize(subdir.size) }}</span>
                          <button
                            class="opacity-0 group-hover:opacity-100 rounded p-1 text-muted-foreground/60 transition-colors hover:bg-muted hover:text-foreground"
                            title="在 Finder 中显示"
                            @click.stop="showInFinder(subdir.path)"
                          >
                            <FolderOpen class="h-3 w-3" />
                          </button>
                        </div>
                      </div>
                    </div>

                    <!-- 空状态 -->
                    <div v-else class="py-2 text-xs text-muted-foreground">
                      暂无子目录
                    </div>
                  </div>
                </div>
              </div>
            </div>
          </CardContent>
        </Card>
      </div>
    </ScrollArea>
  </div>
</template>
