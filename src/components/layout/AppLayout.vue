<script setup lang="ts">
import AppSidebar from "./AppSidebar.vue";
</script>

<template>
  <div class="flex h-screen w-screen overflow-hidden">
    <AppSidebar />
    <main class="relative flex-1">
      <div class="absolute inset-0">
        <slot />
      </div>
    </main>
  </div>
</template>
