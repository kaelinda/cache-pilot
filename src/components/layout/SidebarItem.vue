<script setup lang="ts">
import { computed, ref } from "vue";
import { useRouter, useRoute } from "vue-router";
import {
  Monitor,
  Code,
  Clock,
  Settings,
  Smartphone,
  Globe,
  Server,
  Brain,
  ChevronDown,
  Apple,
} from "lucide-vue-next";
import type { NavItem } from "@/stores/sidebar";
import { cn } from "@/lib/utils";

const props = defineProps<{
  item: NavItem;
  level?: number;
}>();

const router = useRouter();
const route = useRoute();

const iconMap: Record<string, unknown> = {
  Monitor,
  Code,
  Clock,
  Settings,
  Apple,
  Smartphone,
  Globe,
  Server,
  Brain,
};

const icon = computed(() => iconMap[props.item.icon]);

const expanded = ref(true);
const hasChildren = computed(() => !!props.item.children?.length);

const isActive = computed(() => {
  if (hasChildren.value) return false;
  return route.path === props.item.route;
});

const isChildActive = computed(() =>
  props.item.children?.some((c) => route.path === c.route) ?? false
);

function handleClick() {
  if (hasChildren.value) {
    expanded.value = !expanded.value;
  } else {
    router.push(props.item.route);
  }
}
</script>

<template>
  <div>
    <button
      :class="
        cn(
          'flex w-full items-center gap-3 rounded-md px-3 py-2 text-sm transition-colors',
          'hover:bg-accent hover:text-accent-foreground',
          (isActive || isChildActive) && 'bg-accent text-sidebar-active',
          !isActive && !isChildActive && 'text-sidebar-foreground',
          level && level > 0 && 'pl-9'
        )
      "
      @click="handleClick"
    >
      <component :is="icon" class="h-4 w-4 shrink-0" />
      <span class="flex-1 text-left">{{ item.label }}</span>
      <ChevronDown
        v-if="hasChildren"
        :class="cn('h-4 w-4 transition-transform', expanded && 'rotate-180')"
      />
    </button>
    <div v-if="hasChildren && expanded" class="mt-1 space-y-0.5">
      <SidebarItem
        v-for="child in item.children"
        :key="child.id"
        :item="child"
        :level="(level ?? 0) + 1"
      />
    </div>
  </div>
</template>
