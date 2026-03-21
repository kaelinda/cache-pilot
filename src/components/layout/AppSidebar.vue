<script setup lang="ts">
import { useSidebarStore } from "@/stores/sidebar";
import SidebarItem from "./SidebarItem.vue";
import { HardDrive } from "lucide-vue-next";

const sidebar = useSidebarStore();
</script>

<template>
  <aside
    class="flex h-screen w-[260px] flex-col border-r border-border bg-sidebar"
  >
    <!-- App Header -->
    <div class="flex items-center gap-3 px-5 py-5">
      <div
        class="flex h-8 w-8 items-center justify-center rounded-lg bg-primary"
      >
        <HardDrive class="h-4 w-4 text-primary-foreground" />
      </div>
      <div>
        <h1 class="text-sm font-semibold text-foreground">CachePilot</h1>
        <p class="text-xs text-muted-foreground">磁盘清理工具</p>
      </div>
    </div>

    <!-- Navigation -->
    <nav aria-label="主导航" class="flex-1 space-y-1 px-3 py-2">
      <SidebarItem
        v-for="item in sidebar.navItems"
        :key="item.id"
        :item="item"
      />
    </nav>

    <!-- Footer -->
    <div class="border-t border-border px-5 py-3">
      <p class="text-xs text-muted-foreground">v0.1.1</p>
    </div>
  </aside>
</template>
