<script setup lang="ts">
import { ContentHeader } from "@/components/layout";
import { Card, CardContent, CardHeader, CardTitle } from "@/components/ui/card";
import { Switch } from "@/components/ui/switch";
import { Separator } from "@/components/ui/separator";
import { ref, watch, onMounted } from "vue";

const STORAGE_KEY = "cachepilot-settings";

const defaults = {
  autoStart: false,
  minimizeToTray: true,
  checkUpdates: true,
  moveToTrash: true,
  confirmBeforeClean: true,
  keepRecentDays: 7,
  scanHidden: false,
  followSymlinks: false,
};

const settings = ref({ ...defaults });

onMounted(() => {
  const saved = localStorage.getItem(STORAGE_KEY);
  if (saved) {
    try {
      settings.value = { ...defaults, ...JSON.parse(saved) };
    } catch { /* use defaults */ }
  }
});

watch(settings, (val) => {
  localStorage.setItem(STORAGE_KEY, JSON.stringify(val));
}, { deep: true });
</script>

<template>
  <div class="h-full overflow-y-auto p-6">
  <ContentHeader title="设置" description="自定义 CachePilot 的行为和偏好" />

  <div class="space-y-6 max-w-2xl">
    <!-- 通用设置 -->
    <Card>
      <CardHeader>
        <CardTitle class="text-sm font-medium">通用</CardTitle>
      </CardHeader>
      <CardContent class="space-y-4">
        <div class="flex items-center justify-between">
          <div>
            <p class="text-sm font-medium">开机自启</p>
            <p class="text-xs text-muted-foreground">登录时自动启动 CachePilot</p>
          </div>
          <Switch v-model:checked="settings.autoStart" />
        </div>
        <Separator />
        <div class="flex items-center justify-between">
          <div>
            <p class="text-sm font-medium">最小化到托盘</p>
            <p class="text-xs text-muted-foreground">关闭窗口时最小化到系统托盘</p>
          </div>
          <Switch v-model:checked="settings.minimizeToTray" />
        </div>
        <Separator />
        <div class="flex items-center justify-between">
          <div>
            <p class="text-sm font-medium">自动检查更新</p>
            <p class="text-xs text-muted-foreground">启动时检查新版本</p>
          </div>
          <Switch v-model:checked="settings.checkUpdates" />
        </div>
      </CardContent>
    </Card>

    <!-- 清理设置 -->
    <Card>
      <CardHeader>
        <CardTitle class="text-sm font-medium">清理</CardTitle>
      </CardHeader>
      <CardContent class="space-y-4">
        <div class="flex items-center justify-between">
          <div>
            <p class="text-sm font-medium">移到废纸篓</p>
            <p class="text-xs text-muted-foreground">删除文件时先移到废纸篓而非永久删除</p>
          </div>
          <Switch v-model:checked="settings.moveToTrash" />
        </div>
        <Separator />
        <div class="flex items-center justify-between">
          <div>
            <p class="text-sm font-medium">清理前确认</p>
            <p class="text-xs text-muted-foreground">执行清理操作前弹出确认对话框</p>
          </div>
          <Switch v-model:checked="settings.confirmBeforeClean" />
        </div>
      </CardContent>
    </Card>

    <!-- 扫描设置 -->
    <Card>
      <CardHeader>
        <CardTitle class="text-sm font-medium">扫描</CardTitle>
      </CardHeader>
      <CardContent class="space-y-4">
        <div class="flex items-center justify-between">
          <div>
            <p class="text-sm font-medium">扫描隐藏文件</p>
            <p class="text-xs text-muted-foreground">包含以 . 开头的隐藏文件和目录</p>
          </div>
          <Switch v-model:checked="settings.scanHidden" />
        </div>
        <Separator />
        <div class="flex items-center justify-between">
          <div>
            <p class="text-sm font-medium">跟随符号链接</p>
            <p class="text-xs text-muted-foreground">扫描时跟随符号链接目录</p>
          </div>
          <Switch v-model:checked="settings.followSymlinks" />
        </div>
      </CardContent>
    </Card>

    <!-- 关于 -->
    <Card>
      <CardHeader>
        <CardTitle class="text-sm font-medium">关于</CardTitle>
      </CardHeader>
      <CardContent>
        <div class="space-y-2 text-sm">
          <div class="flex justify-between">
            <span class="text-muted-foreground">版本</span>
            <span>0.1.1</span>
          </div>
          <div class="flex justify-between">
            <span class="text-muted-foreground">引擎</span>
            <span>Tauri v2 + Vue 3</span>
          </div>
          <div class="flex justify-between">
            <span class="text-muted-foreground">许可证</span>
            <span>MIT</span>
          </div>
        </div>
      </CardContent>
    </Card>
  </div>
  </div>
</template>
