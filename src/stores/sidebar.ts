import { defineStore } from "pinia";
import { ref } from "vue";

export interface NavItem {
  id: string;
  label: string;
  icon: string;
  route: string;
  children?: NavItem[];
}

export const useSidebarStore = defineStore("sidebar", () => {
  const collapsed = ref(false);
  const activeId = ref("overview");

  const navItems = ref<NavItem[]>([
    {
      id: "overview",
      label: "系统概览",
      icon: "Monitor",
      route: "/overview",
    },
    {
      id: "developer",
      label: "开发者场景",
      icon: "Code",
      route: "/developer/ios",
      children: [
        { id: "ios", label: "iOS 开发", icon: "Apple", route: "/developer/ios" },
        { id: "android", label: "Android 开发", icon: "Smartphone", route: "/developer/android" },
        { id: "web", label: "Web 前端", icon: "Globe", route: "/developer/web" },
        { id: "backend", label: "后端服务", icon: "Server", route: "/developer/backend" },
        { id: "ai", label: "AI / ML", icon: "Brain", route: "/developer/ai" },
      ],
    },
    {
      id: "scheduler",
      label: "自动化",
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

  function setActive(id: string) {
    activeId.value = id;
  }

  function toggleCollapsed() {
    collapsed.value = !collapsed.value;
  }

  return { collapsed, activeId, navItems, setActive, toggleCollapsed };
});
