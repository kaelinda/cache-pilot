<script setup lang="ts">
import { computed, watch } from "vue";
import { useRoute } from "vue-router";
import { ContentHeader } from "@/components/layout";
import { useScanStore } from "@/stores/scan";
import { useSidebarStore } from "@/stores/sidebar";
import ScanTrigger from "@/components/scan/ScanTrigger.vue";
import ScanProgress from "@/components/scan/ScanProgress.vue";
import ScanResults from "@/components/scan/ScanResults.vue";
import CleanProgress from "@/components/clean/CleanProgress.vue";
import CleanSummary from "@/components/clean/CleanSummary.vue";

const route = useRoute();
const scan = useScanStore();
const sidebar = useSidebarStore();

const scene = computed(() => (route.params.scene as string) || "ios");

const sceneLabels: Record<string, { title: string; description: string }> = {
  ios: { title: "iOS 开发", description: "清理 Xcode、模拟器、CocoaPods 等 iOS 开发缓存" },
  android: { title: "Android 开发", description: "清理 Gradle、AVD、SDK 等 Android 开发缓存" },
  web: { title: "Web 前端", description: "清理 node_modules、构建产物等前端开发缓存" },
  backend: { title: "后端服务", description: "清理 Docker、日志、构建缓存等后端开发文件" },
  ai: { title: "AI / ML", description: "清理模型缓存、数据集缓存等 AI 开发文件" },
};

const currentScene = computed(() => sceneLabels[scene.value] ?? sceneLabels.ios);

watch(scene, () => {
  sidebar.setActive(scene.value);
  scan.reset();
});
</script>

<template>
  <ContentHeader :title="currentScene.title" :description="currentScene.description" />

  <!-- IDLE -->
  <ScanTrigger v-if="scan.phase === 'idle'" :scene="scene" />

  <!-- SCANNING -->
  <ScanProgress v-else-if="scan.phase === 'scanning'" />

  <!-- SCAN_COMPLETE -->
  <ScanResults v-else-if="scan.phase === 'scan_complete'" :scene="scene" />

  <!-- CLEANING -->
  <CleanProgress v-else-if="scan.phase === 'cleaning'" />

  <!-- CLEAN_COMPLETE -->
  <CleanSummary v-else-if="scan.phase === 'clean_complete'" :scene="scene" />
</template>
