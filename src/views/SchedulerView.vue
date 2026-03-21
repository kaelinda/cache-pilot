<script setup lang="ts">
import { ContentHeader } from "@/components/layout";
import { Card, CardContent, CardHeader, CardTitle } from "@/components/ui/card";
import { Clock, Play, CheckCircle, AlertCircle } from "lucide-vue-next";
</script>

<template>
  <div class="h-full overflow-y-auto p-6">
  <ContentHeader title="自动化" description="配置定时清理任务，让 CachePilot 自动守护磁盘空间" />

  <div class="grid grid-cols-2 gap-4 mb-6 xl:grid-cols-4">
    <Card>
      <CardContent class="flex items-center gap-3 pt-6">
        <Clock class="h-8 w-8 text-muted-foreground" />
        <div>
          <p class="text-2xl font-bold">0</p>
          <p class="text-xs text-muted-foreground">总任务数</p>
        </div>
      </CardContent>
    </Card>
    <Card>
      <CardContent class="flex items-center gap-3 pt-6">
        <Play class="h-8 w-8 text-green-500" />
        <div>
          <p class="text-2xl font-bold">0</p>
          <p class="text-xs text-muted-foreground">活跃任务</p>
        </div>
      </CardContent>
    </Card>
    <Card>
      <CardContent class="flex items-center gap-3 pt-6">
        <CheckCircle class="h-8 w-8 text-blue-500" />
        <div>
          <p class="text-2xl font-bold">0 B</p>
          <p class="text-xs text-muted-foreground">累计清理</p>
        </div>
      </CardContent>
    </Card>
    <Card>
      <CardContent class="flex items-center gap-3 pt-6">
        <AlertCircle class="h-8 w-8 text-muted-foreground" />
        <div>
          <p class="text-2xl font-bold">-</p>
          <p class="text-xs text-muted-foreground">上次执行</p>
        </div>
      </CardContent>
    </Card>
  </div>

  <Card>
    <CardHeader>
      <CardTitle class="text-sm font-medium">定时任务列表</CardTitle>
    </CardHeader>
    <CardContent>
      <div class="flex items-center justify-center py-12 text-muted-foreground">
        <p>暂无定时任务，功能将在后续版本中提供</p>
      </div>
    </CardContent>
  </Card>
  </div>
</template>
