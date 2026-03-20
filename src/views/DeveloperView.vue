<script setup lang="ts">
import { computed, watch } from "vue";
import { useRoute } from "vue-router";
import { ContentHeader } from "@/components/layout";
import { useScanStore } from "@/stores/scan";
import { useCleanStore } from "@/stores/clean";
import ScanTrigger from "@/components/scan/ScanTrigger.vue";
import ScanProgress from "@/components/scan/ScanProgress.vue";
import ScanResults from "@/components/scan/ScanResults.vue";
import CleanProgress from "@/components/clean/CleanProgress.vue";
import CleanSummary from "@/components/clean/CleanSummary.vue";

const route = useRoute();
const scan = useScanStore();
const clean = useCleanStore();

const scene = computed(() => (route.params.scene as string) || "ios");

const sceneLabels: Record<string, { title: string; description: string }> = {
  ios: { title: "iOS 开发", description: "清理 Xcode、模拟器、CocoaPods 等 iOS 开发缓存" },
  android: { title: "Android 开发", description: "清理 Gradle、AVD、SDK 等 Android 开发缓存" },
  web: { title: "Web 前端", description: "清理 node_modules、构建产物等前端开发缓存" },
  backend: { title: "后端开发", description: "清理 Docker、日志、构建缓存等后端开发文件" },
  ai: { title: "AI / ML", description: "清理模型缓存、数据集缓存等 AI 开发文件" },
  agent: { title: "Agent 开发", description: "清理 LLM 缓存、向量数据库、Agent 框架缓存" },
};

const currentScene = computed(() => sceneLabels[scene.value] ?? sceneLabels.ios);

watch(scene, () => {
  scan.reset();
});

// 清理完成后切换 phase
watch(() => clean.result, (val) => {
  if (val && scan.phase === "cleaning") {
    scan.phase = "clean_complete";
  }
});
</script>

<template>
  <div class="h-full overflow-y-auto p-6">
    <ContentHeader :title="currentScene.title" :description="currentScene.description" />

    <ScanTrigger v-if="scan.phase === 'idle'" :scene="scene" />
    <ScanProgress v-else-if="scan.phase === 'scanning'" />
    <ScanResults v-else-if="scan.phase === 'scan_complete'" :scene="scene" />
    <CleanProgress v-else-if="scan.phase === 'cleaning'" />
    <CleanSummary v-else-if="scan.phase === 'clean_complete'" :scene="scene" />
  </div>
</template>
