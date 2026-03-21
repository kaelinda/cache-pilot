<script setup lang="ts">
import { computed } from "vue";
import { useRouter, useRoute } from "vue-router";
import {
  Monitor,
  Code2,
  Clock,
  Settings,
  Smartphone,
  Globe,
  Server,
  Cpu,
  Bot,
  ChevronRight,
  Apple,
  Layers,
  LayoutGrid,
  Trash2,
  HardDrive,
} from "lucide-vue-next";
import type { NavItem } from "@/stores/sidebar";
import { useSidebarStore } from "@/stores/sidebar";
import { cn } from "@/lib/utils";

const props = defineProps<{
  item: NavItem;
  isChild?: boolean;
}>();

const router = useRouter();
const route = useRoute();
const sidebar = useSidebarStore();

const iconMap: Record<string, unknown> = {
  Monitor,
  Code2,
  Clock,
  Settings,
  Apple,
  Smartphone,
  Globe,
  Server,
  Cpu,
  Bot,
  Layers,
  LayoutGrid,
  Trash2,
  HardDrive,
};

const icon = computed(() => iconMap[props.item.icon]);

const isExpanded = computed(() =>
  props.item.isMode ? sidebar.expandedModes.has(props.item.id) : false
);

const isActive = computed(() => {
  if (props.item.isMode || props.item.isSection) return false;
  return route.path === props.item.route;
});

const isChildActive = computed(() =>
  props.item.children?.some((c) => route.path === c.route) ?? false
);

function handleClick() {
  if (props.item.isSection) return;
  if (props.item.isMode) {
    sidebar.toggleMode(props.item.id);
  } else {
    router.push(props.item.route);
  }
}
</script>

<template>
  <!-- Section title -->
  <div v-if="item.isSection" class="px-3 pb-1 pt-4">
    <span class="text-xs font-medium text-muted-foreground">{{ item.label }}</span>
  </div>

  <!-- Mode or leaf item -->
  <div v-else>
    <button
      :class="
        cn(
          'flex w-full items-center gap-3 rounded-md px-3 py-2 text-sm transition-colors',
          'hover:bg-accent hover:text-accent-foreground',
          'focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-ring focus-visible:ring-offset-2 focus-visible:ring-offset-background',
          isActive && 'bg-accent text-sidebar-active border-l-2 border-sidebar-accent',
          isChildActive && !item.isMode && 'bg-accent text-sidebar-active border-l-2 border-sidebar-accent',
          (item.isMode && isChildActive) && 'text-foreground',
          !isActive && !isChildActive && 'text-sidebar-foreground',
          item.isMode && 'font-semibold',
          isChild && 'py-1.5 pl-7 text-[13px]',
        )
      "
      :aria-expanded="item.isMode ? isExpanded : undefined"
      :aria-current="isActive ? 'page' : undefined"
      @click="handleClick"
    >
      <component v-if="icon" :is="icon" :class="cn('shrink-0', isChild ? 'h-3.5 w-3.5' : 'h-4 w-4')" />
      <span class="flex-1 text-left">{{ item.label }}</span>
      <ChevronRight
        v-if="item.isMode"
        :class="cn('h-4 w-4 text-muted-foreground transition-transform duration-200', isExpanded && 'rotate-90')"
      />
    </button>

    <!-- Children (sub-items) -->
    <Transition name="sidebar-expand">
      <div v-if="item.isMode && isExpanded">
        <div class="mt-0.5 space-y-0.5">
          <SidebarItem
            v-for="child in item.children"
            :key="child.id"
            :item="child"
            :is-child="true"
          />
        </div>
      </div>
    </Transition>
  </div>
</template>
