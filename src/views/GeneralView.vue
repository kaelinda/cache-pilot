<script setup lang="ts">
import { computed, ref, watch } from "vue";
import { useRoute } from "vue-router";
import { invoke } from "@tauri-apps/api/core";
import { useScanStore } from "@/stores/scan";
import { useCleanStore } from "@/stores/clean";
import { useFormatSize } from "@/composables";
import { Badge } from "@/components/ui/badge";
import { Button } from "@/components/ui/button";
import { Checkbox } from "@/components/ui/checkbox";
import ScanTrigger from "@/components/scan/ScanTrigger.vue";
import ScanProgress from "@/components/scan/ScanProgress.vue";
import CleanProgress from "@/components/clean/CleanProgress.vue";
import CleanSummary from "@/components/clean/CleanSummary.vue";
import {
  LayoutGrid,
  Search,
  RotateCw,
  Settings,
  ChevronDown,
  ChevronRight,
  Trash2,
  Globe,
  Mail,
  FileText,
  Download,
  HardDrive,
  Code2,
  AlertTriangle,
  FolderOpen,
  Loader,
  X,
} from "lucide-vue-next";
import type { CleanMode, RuleGroup } from "@/types";

const route = useRoute();
const scan = useScanStore();
const clean = useCleanStore();
const { formatSize } = useFormatSize();

const sub = computed(() => (route.params.sub as string) || "basic");

const sceneMap: Record<string, string> = {
  basic: "general_basic",
  "large-files": "general_large",
  dev: "general_dev",
};
const scene = computed(() => sceneMap[sub.value] ?? "general_basic");

const subLabels: Record<string, { title: string; desc: string }> = {
  basic: {
    title: "基础分类",
    desc: "Basic Category · 废纸篓、Chrome、邮件等日常缓存",
  },
  "large-files": {
    title: "大文件",
    desc: "Large Files · 扫描磁盘中超过 100MB 的大文件",
  },
  dev: {
    title: "专业开发",
    desc: "Pro Dev · 聚合所有开发工具链缓存",
  },
};
const currentSub = computed(() => subLabels[sub.value] ?? subLabels.basic);

watch(sub, () => scan.reset());

// 清理完成后切换 phase
watch(() => clean.result, (val) => {
  if (val && scan.phase === "cleaning") {
    scan.phase = "clean_complete";
  }
});

// ── 图标映射 ──
const groupIconMap: Record<string, typeof Trash2> = {
  trash: Trash2,
  browser_caches: Globe,
  mail_caches: Mail,
  system_logs: FileText,
  downloads: Download,
  large_videos: HardDrive,
  large_archives: HardDrive,
  large_others: HardDrive,
  dev_general: Code2,
};
function groupIcon(groupId: string) {
  return groupIconMap[groupId] ?? HardDrive;
}

// ── 折叠状态 ──
const collapsedGroups = ref<Set<string>>(new Set());
function toggleCollapse(groupId: string) {
  if (collapsedGroups.value.has(groupId)) {
    collapsedGroups.value.delete(groupId);
  } else {
    collapsedGroups.value.add(groupId);
  }
}
function isExpanded(groupId: string) {
  return !collapsedGroups.value.has(groupId);
}

// ── 统计指标 ──
const totalRules = computed(() => {
  if (!scan.result) return 0;
  return scan.result.groups.reduce((sum, g) => sum + g.rules.length, 0);
});
const safeRulesCount = computed(() => {
  return scan.filteredGroups.reduce(
    (sum, g) => sum + g.rules.filter((r) => r.safetyLevel === "safe").length,
    0,
  );
});
const needsReviewCount = computed(() => {
  return scan.filteredGroups.reduce(
    (sum, g) => sum + g.rules.filter((r) => r.safetyLevel !== "safe").length,
    0,
  );
});

// ── Tab / Mode ──
const tabs: { id: CleanMode; label: string }[] = [
  { id: "safe", label: "安全清理" },
  { id: "balanced", label: "平衡清理" },
  { id: "deep", label: "深度清理" },
];

// ── 清理 ──
function handleClean() {
  const selectedRules = scan.filteredGroups
    .flatMap((g) => g.rules.filter((r) => r.checked).map((r) => ({ name: r.name, path: r.path, size: r.size })));
  if (selectedRules.length === 0) return;
  const selectedPaths = selectedRules.map((r) => r.path);
  scan.phase = "cleaning";
  clean.startClean(selectedPaths, true, selectedRules);
}

// ── 分组大小 ──
function groupSize(group: RuleGroup) {
  return group.rules.reduce((s, r) => s + r.size, 0);
}

// ── 是否深度模式 ──
const isDeepMode = computed(() => scan.activeMode === "deep");

// ── Show in Finder ──
async function showInFinder(path: string) {
  try {
    await invoke("show_in_finder", { path });
  } catch (e) {
    console.error("Show in Finder failed:", e);
  }
}
</script>

<template>
  <div class="flex h-full flex-col">
    <!-- ═══ 非扫描完成阶段：使用通用组件 ═══ -->
    <template v-if="scan.phase === 'idle'">
      <div class="flex-1 overflow-y-auto p-6">
        <div class="mb-6">
          <div class="flex items-center gap-3">
            <div class="flex h-[42px] w-[42px] items-center justify-center rounded-xl bg-muted">
              <LayoutGrid class="h-5 w-5 text-primary" />
            </div>
            <div>
              <div class="flex items-center gap-2.5">
                <h2 class="text-lg font-semibold text-foreground">{{ currentSub.title }}</h2>
                <Badge variant="outline" class="gap-1 border-emerald-500/30 bg-emerald-500/10 text-emerald-500">
                  <span class="h-1.5 w-1.5 rounded-full bg-emerald-500" />
                  通用模式
                </Badge>
              </div>
              <p class="text-[13px] text-muted-foreground">{{ currentSub.desc }}</p>
            </div>
          </div>
        </div>
        <ScanTrigger :scene="scene" />
      </div>
    </template>

    <template v-else-if="scan.phase === 'scanning'">
      <div class="flex-1 overflow-y-auto p-6">
        <ScanProgress />
      </div>
    </template>

    <template v-else-if="scan.phase === 'cleaning'">
      <!-- Top Bar -->
      <div class="flex items-center justify-between border-b border-border px-7 py-3.5">
        <div class="flex items-center gap-4">
          <div class="flex h-[42px] w-[42px] items-center justify-center rounded-xl bg-muted">
            <LayoutGrid class="h-5 w-5 text-primary" />
          </div>
          <div>
            <div class="flex items-center gap-2.5">
              <h2 class="text-lg font-semibold text-foreground">{{ currentSub.title }}</h2>
              <Badge variant="outline" class="gap-1.5 border-amber-500/30 bg-amber-500/10 text-amber-500">
                <span class="h-2 w-2 rounded-full bg-amber-500" />
                清理中...
              </Badge>
            </div>
            <p class="text-[13px] text-muted-foreground">{{ currentSub.desc }}</p>
          </div>
        </div>
        <div class="flex items-center gap-1">
          <Button variant="ghost" size="icon" class="h-9 w-9 text-muted-foreground opacity-40" disabled>
            <RotateCw class="h-3.5 w-3.5" />
          </Button>
        </div>
      </div>

      <!-- Content Area -->
      <div class="flex flex-1 flex-col overflow-y-auto px-7 py-5">
        <CleanProgress />
      </div>

      <!-- Action Bar -->
      <div class="flex items-center justify-between border-t border-border bg-card px-8 py-4">
        <div class="flex items-center gap-6 font-mono text-[13px]">
          <span class="flex items-center gap-1.5 text-amber-500">
            <Loader class="h-4 w-4" />
            正在清理 {{ clean.progress?.cleanedFiles ?? 0 }} / {{ clean.progress?.totalFiles ?? 0 }} 项
          </span>
          <span class="flex items-center gap-1.5 text-muted-foreground">
            <HardDrive class="h-4 w-4" />
            已释放 {{ formatSize(clean.progress?.cleanedSize ?? 0) }}
          </span>
        </div>
        <Button variant="destructive" size="sm" class="gap-1.5" @click="scan.cancelScan(); clean.reset(); scan.phase = 'idle'">
          <X class="h-4 w-4" />
          取消清理
        </Button>
      </div>
    </template>

    <template v-else-if="scan.phase === 'clean_complete'">
      <div class="flex flex-1 flex-col overflow-y-auto p-6">
        <CleanSummary :scene="scene" />
      </div>
    </template>

    <!-- ═══ 扫描完成：匹配设计稿布局 ═══ -->
    <template v-else-if="scan.phase === 'scan_complete'">
      <!-- Top Bar -->
      <div class="flex items-center justify-between border-b border-border px-7 py-3.5">
        <div class="flex items-center gap-4">
          <div class="flex h-[42px] w-[42px] items-center justify-center rounded-xl bg-muted">
            <LayoutGrid class="h-5 w-5 text-primary" />
          </div>
          <div>
            <div class="flex items-center gap-2.5">
              <h2 class="text-lg font-semibold text-foreground">{{ currentSub.title }}</h2>
              <Badge variant="outline" class="gap-1 border-emerald-500/30 bg-emerald-500/10 text-emerald-500">
                <span class="h-1.5 w-1.5 rounded-full bg-emerald-500" />
                通用模式
              </Badge>
            </div>
            <p class="text-[13px] text-muted-foreground">{{ currentSub.desc }}</p>
          </div>
        </div>
        <div class="flex items-center gap-1">
          <Button variant="ghost" size="icon" class="h-9 w-9 text-muted-foreground">
            <Search class="h-4 w-4" />
          </Button>
          <Button variant="ghost" size="sm" class="gap-1.5 text-emerald-500" @click="scan.startScan(scene)">
            <RotateCw class="h-3.5 w-3.5" />
            <span class="font-mono text-[13px]">$ 扫描</span>
          </Button>
          <Button variant="ghost" size="icon" class="h-9 w-9 text-muted-foreground">
            <Settings class="h-4 w-4" />
          </Button>
        </div>
      </div>

      <!-- Compact Stats Bar -->
      <div class="px-7 pt-3.5">
        <div class="flex gap-4 rounded-[10px] border border-border bg-card px-7 py-3.5">
          <div class="flex-1">
            <p class="text-[11px] font-medium text-muted-foreground">已扫描项目</p>
            <p class="font-mono text-[22px] font-bold text-foreground">{{ totalRules }}</p>
          </div>
          <div class="flex-1">
            <p class="text-[11px] font-medium" :class="isDeepMode ? 'text-red-500' : 'text-emerald-500'">可清理空间</p>
            <p class="font-mono text-[22px] font-bold" :class="isDeepMode ? 'text-red-500' : 'text-emerald-500'">
              {{ formatSize(scan.filteredTotalSize) }}
            </p>
          </div>
          <div class="flex-1">
            <p class="text-[11px] font-medium text-muted-foreground">安全项目</p>
            <p class="font-mono text-[22px] font-bold text-foreground">{{ safeRulesCount }}</p>
          </div>
          <div class="flex-1">
            <p class="text-[11px] font-medium" :class="isDeepMode ? 'text-red-500' : 'text-amber-500'">需确认项目</p>
            <p class="font-mono text-[22px] font-bold text-foreground">{{ needsReviewCount }}</p>
          </div>
        </div>
      </div>

      <!-- Tabs -->
      <div class="px-7 pt-3.5">
        <div class="inline-flex rounded-lg border border-border bg-muted/50 p-1">
          <button
            v-for="tab in tabs"
            :key="tab.id"
            class="rounded-md px-4 py-1.5 font-mono text-[13px] transition-colors"
            :class="
              scan.activeMode === tab.id
                ? 'bg-background text-foreground shadow-sm'
                : 'text-muted-foreground hover:text-foreground'
            "
            @click="scan.setMode(tab.id)"
          >
            {{ tab.label }}
          </button>
        </div>
      </div>

      <!-- Deep Mode Warning -->
      <div v-if="isDeepMode" class="px-7 pt-3.5">
        <div class="flex items-center gap-2.5 rounded-lg border border-red-500/25 bg-red-500/8 px-4 py-3">
          <AlertTriangle class="h-[18px] w-[18px] shrink-0 text-red-500" />
          <p class="text-[13px] text-red-500">
            深度清理模式 · 将清理所有可识别缓存，包括可能影响应用启动速度的项目
          </p>
        </div>
      </div>

      <!-- Rule Groups (Scrollable) -->
      <div class="flex-1 space-y-3.5 overflow-y-auto px-7 py-5">
        <div
          v-for="group in scan.filteredGroups"
          :key="group.id"
          class="overflow-hidden rounded-lg border border-border bg-card shadow-sm"
        >
          <!-- Group Header -->
          <button
            class="flex w-full items-center justify-between px-4 py-3 text-left transition-colors hover:bg-muted/30"
            :class="{ 'border-b border-border': isExpanded(group.id) && group.rules.length > 0 }"
            @click="toggleCollapse(group.id)"
          >
            <div class="flex items-center gap-2.5">
              <component :is="groupIcon(group.id)" class="h-[18px] w-[18px] text-primary" />
              <span class="text-[15px] font-semibold text-foreground">{{ group.name }}</span>
              <Badge variant="outline" class="text-[11px]">{{ group.rules.length }} 项</Badge>
            </div>
            <div class="flex items-center gap-2">
              <span class="text-[13px] font-medium text-muted-foreground">
                {{ formatSize(groupSize(group)) }}
              </span>
              <component
                :is="isExpanded(group.id) ? ChevronDown : ChevronRight"
                class="h-4 w-4 text-muted-foreground"
              />
            </div>
          </button>

          <!-- Group Items -->
          <div v-if="isExpanded(group.id)">
            <div
              v-for="(rule, idx) in group.rules"
              :key="rule.id"
              class="flex items-center justify-between px-4 py-2.5"
              :class="{ 'border-b border-border': idx < group.rules.length - 1 }"
            >
              <div class="flex items-center gap-3">
                <Checkbox
                  :model-value="rule.checked"
                  @update:model-value="scan.toggleRule(group.id, rule.id)"
                />
                <div>
                  <span class="text-[13px] text-foreground">{{ rule.name }}</span>
                  <span class="ml-2 text-[13px] text-muted-foreground">{{ rule.description }}</span>
                </div>
              </div>
              <div class="flex items-center gap-2.5">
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
                <span class="text-[13px] font-medium text-muted-foreground">
                  {{ formatSize(rule.size) }}
                </span>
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
        </div>
      </div>

      <!-- Bottom Action Bar -->
      <div class="flex items-center justify-between border-t border-border bg-card px-8 py-4">
        <div class="flex items-center gap-6 font-mono text-[13px] text-muted-foreground">
          <span>
            已选择 <span class="font-semibold text-foreground">{{ scan.selectedCount }}</span> 项
          </span>
          <span>
            共 <span class="font-semibold text-foreground">{{ formatSize(scan.selectedSize) }}</span>
          </span>
          <span class="text-emerald-500">
            <span class="mr-1">*</span>{{ scan.filteredGroups.length }} 个分组
          </span>
        </div>
        <div class="flex items-center gap-3">
          <Button variant="outline" size="sm" @click="scan.reset()">取消选择</Button>
          <Button size="sm" :disabled="scan.selectedSize === 0" @click="handleClean">
            确认清理
          </Button>
        </div>
      </div>
    </template>
  </div>
</template>
