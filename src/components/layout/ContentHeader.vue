<script setup lang="ts">
defineProps<{
  title: string;
  description?: string;
}>();
</script>

<template>
  <div class="mb-6">
    <h2 class="text-2xl font-bold tracking-tight text-foreground">
      {{ title }}
    </h2>
    <p v-if="description" class="mt-1 text-sm text-muted-foreground">
      {{ description }}
    </p>
  </div>
</template>
