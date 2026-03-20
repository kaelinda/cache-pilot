import { defineStore } from "pinia";
import { ref } from "vue";

export interface NavItem {
  id: string;
  label: string;
  icon: string;
  route: string;
  /** 是否为模式父节点（可展开/收起，不跳转） */
  isMode?: boolean;
  /** 是否为分区标题 */
  isSection?: boolean;
  children?: NavItem[];
}

export const useSidebarStore = defineStore("sidebar", () => {
  const collapsed = ref(false);
  /** 当前展开的模式 id 集合（支持多个同时展开） */
  const expandedModes = ref<Set<string>>(new Set(["deep"]));

  const navItems = ref<NavItem[]>([
    {
      id: "overview",
      label: "系统概览",
      icon: "Monitor",
      route: "/overview",
    },
    {
      id: "mode-section",
      label: "清理模式",
      icon: "",
      route: "",
      isSection: true,
    },
    {
      id: "deep",
      label: "开发者模式",
      icon: "Layers",
      route: "",
      isMode: true,
      children: [
        { id: "deep-ios", label: "iOS 开发", icon: "Apple", route: "/deep/ios" },
        { id: "deep-android", label: "Android 开发", icon: "Smartphone", route: "/deep/android" },
        { id: "deep-web", label: "Web 前端", icon: "Globe", route: "/deep/web" },
        { id: "deep-backend", label: "后端开发", icon: "Server", route: "/deep/backend" },
        { id: "deep-ai", label: "AI / ML", icon: "Cpu", route: "/deep/ai" },
        { id: "deep-agent", label: "Agent 开发", icon: "Bot", route: "/deep/agent" },
      ],
    },
    {
      id: "general",
      label: "通用模式",
      icon: "LayoutGrid",
      route: "",
      isMode: true,
      children: [
        { id: "gn-basic", label: "基础分类", icon: "Trash2", route: "/general/basic" },
        { id: "gn-large", label: "大文件", icon: "HardDrive", route: "/general/large-files" },
        { id: "gn-dev", label: "专业开发", icon: "Code2", route: "/general/dev" },
      ],
    },
    {
      id: "scheduler",
      label: "定时守护",
      icon: "Clock",
      route: "/scheduler",
    },
    {
      id: "settings",
      label: "设置",
      icon: "Settings",
      route: "/settings",
    },
  ]);

  function toggleCollapsed() {
    collapsed.value = !collapsed.value;
  }

  function toggleMode(modeId: string) {
    const next = new Set(expandedModes.value);
    if (next.has(modeId)) {
      next.delete(modeId);
    } else {
      next.add(modeId);
    }
    expandedModes.value = next;
  }

  return { collapsed, expandedModes, navItems, toggleCollapsed, toggleMode };
});
