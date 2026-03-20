<script setup lang="ts">
import { ref, computed, onMounted, onUnmounted } from "vue";
import { useCleanStore } from "@/stores/clean";
import { useFormatSize } from "@/composables";
import { Terminal, Check } from "lucide-vue-next";

const clean = useCleanStore();
const { formatSize } = useFormatSize();

// 计时器
const elapsed = ref(0);
let timer: ReturnType<typeof setInterval> | null = null;

onMounted(() => {
  timer = setInterval(() => {
    if (clean.startTime > 0) {
      elapsed.value = Math.floor((Date.now() - clean.startTime) / 1000);
    }
  }, 500);
});
onUnmounted(() => {
  if (timer) clearInterval(timer);
});

const elapsedText = computed(() => {
  const s = elapsed.value;
  const m = Math.floor(s / 60);
  const sec = s % 60;
  return `${String(m).padStart(2, "0")}:${String(sec).padStart(2, "0")}`;
});

const progressPercent = computed(() => Math.round(clean.progress?.progress ?? 0));

// 从 currentFile 提取文件名
function fileName(path: string) {
  return path.split("/").pop() || path;
}

// 规则状态
function ruleStatus(idx: number): "done" | "active" | "pending" {
  const ai = clean.activeRuleIndex;
  if (ai < 0) return "pending";
  if (idx < ai) return "done";
  if (idx === ai) return "active";
  return "pending";
}
</script>

<template>
  <div class="flex flex-1 flex-col gap-6">
    <!-- Progress Card -->
    <div class="rounded-lg border border-border bg-card p-7 shadow-md">
      <div class="flex items-center justify-between">
        <span class="font-[IBM_Plex_Mono] text-lg font-semibold text-foreground">正在清理文件...</span>
        <span class="font-[JetBrains_Mono] text-2xl font-bold text-emerald-500">{{ progressPercent }}%</span>
      </div>
      <!-- Progress Bar -->
      <div class="mt-5 h-2.5 overflow-hidden rounded-full bg-secondary">
        <div
          class="h-full rounded-full bg-gradient-to-r from-emerald-500 to-emerald-600 transition-all duration-300"
          :style="{ width: `${progressPercent}%` }"
        />
      </div>
      <div class="mt-5 flex items-center justify-between font-[JetBrains_Mono] text-[13px] text-muted-foreground">
        <span class="truncate pr-4">
          {{ clean.progress ? `正在删除: ${fileName(clean.progress.currentFile)}` : '准备中...' }}
        </span>
        <span class="shrink-0">已用时 {{ elapsedText }}</span>
      </div>
    </div>

    <!-- Stats Row -->
    <div class="grid grid-cols-3 gap-4">
      <!-- stat1: 已清理项目 -->
      <div class="rounded-lg border border-border bg-card p-5 shadow-md">
        <p class="font-[IBM_Plex_Mono] text-xs text-muted-foreground">已清理项目</p>
        <p class="mt-2 font-[JetBrains_Mono] text-[22px] font-bold text-foreground">
          {{ clean.progress?.cleanedFiles ?? 0 }} / {{ clean.progress?.totalFiles ?? 0 }}
        </p>
        <span class="mt-2 inline-block rounded bg-emerald-500/15 px-1.5 py-0.5 font-[JetBrains_Mono] text-[11px] text-emerald-500">
          processing...
        </span>
      </div>
      <!-- stat2: 已释放空间 -->
      <div class="rounded-lg border border-emerald-500 bg-card p-5 shadow-md">
        <p class="font-[IBM_Plex_Mono] text-xs text-emerald-500">已释放空间</p>
        <p class="mt-2 font-[JetBrains_Mono] text-[22px] font-bold text-emerald-500">
          {{ formatSize(clean.progress?.cleanedSize ?? 0) }}
        </p>
        <span class="mt-2 inline-block rounded bg-emerald-500/15 px-1.5 py-0.5 font-[JetBrains_Mono] text-[11px] text-emerald-500">
          / {{ formatSize(clean.progress?.totalSize ?? 0) }} 目标
        </span>
      </div>
      <!-- stat3: 跳过项目 -->
      <div class="rounded-lg border border-border bg-card p-5 shadow-md">
        <p class="font-[IBM_Plex_Mono] text-xs text-muted-foreground">跳过项目</p>
        <p class="mt-2 font-[JetBrains_Mono] text-[22px] font-bold text-foreground">0</p>
        <span class="mt-2 inline-block rounded bg-zinc-800 px-1.5 py-0.5 font-[JetBrains_Mono] text-[11px] text-muted-foreground">
          no errors
        </span>
      </div>
    </div>

    <!-- Cleaning Log -->
    <div class="flex flex-1 flex-col overflow-hidden rounded-lg border border-border bg-card shadow-md">
      <!-- Log Header -->
      <div class="flex items-center justify-between border-b border-border px-4 py-3">
        <div class="flex items-center gap-2">
          <Terminal class="h-4 w-4 text-muted-foreground" />
          <span class="font-[IBM_Plex_Mono] text-sm font-semibold text-foreground">清理日志</span>
        </div>
        <span class="font-[JetBrains_Mono] text-xs text-muted-foreground">
          {{ clean.selectedRules.length }} 条记录
        </span>
      </div>
      <!-- Log Entries -->
      <div class="flex-1 overflow-y-auto py-2">
        <div
          v-for="(rule, idx) in clean.selectedRules"
          :key="rule.path"
          class="flex items-center gap-3 px-4 py-2"
          :class="{
            'bg-emerald-500/[0.06]': ruleStatus(idx) === 'active',
            'opacity-40': ruleStatus(idx) === 'pending',
          }"
        >
          <!-- Status Icon -->
          <template v-if="ruleStatus(idx) === 'done'">
            <Check class="h-3.5 w-3.5 shrink-0 text-emerald-500" :stroke-width="3" />
          </template>
          <template v-else-if="ruleStatus(idx) === 'active'">
            <span class="h-2.5 w-2.5 shrink-0 rounded-full bg-amber-500" />
          </template>
          <template v-else>
            <span class="h-2 w-2 shrink-0 rounded-full bg-muted-foreground" />
          </template>
          <!-- Name -->
          <span
            class="flex-1 truncate font-[JetBrains_Mono] text-[13px]"
            :class="ruleStatus(idx) === 'active' ? 'font-medium text-amber-500' : 'text-foreground'"
          >
            {{ ruleStatus(idx) === 'active' ? `正在清理: ${rule.name}...` : rule.name }}
          </span>
          <!-- Size -->
          <span
            class="shrink-0 font-[JetBrains_Mono] text-xs"
            :class="ruleStatus(idx) === 'active' ? 'text-amber-500/50' : 'text-muted-foreground'"
          >
            {{ ruleStatus(idx) === 'done' ? '—' : '~' }} {{ formatSize(rule.size) }}
          </span>
        </div>
      </div>
    </div>
  </div>
</template>
