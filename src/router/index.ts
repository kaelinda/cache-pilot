import { createRouter, createWebHashHistory } from "vue-router";

const router = createRouter({
  history: createWebHashHistory(),
  routes: [
    {
      path: "/",
      redirect: "/deep/ios",
    },
    {
      path: "/overview",
      name: "overview",
      component: () => import("@/views/SystemOverview.vue"),
    },
    {
      path: "/deep/:scene",
      name: "deep",
      component: () => import("@/views/DeveloperView.vue"),
    },
    {
      path: "/general/:sub",
      name: "general",
      component: () => import("@/views/GeneralView.vue"),
    },
    {
      path: "/scheduler",
      name: "scheduler",
      component: () => import("@/views/SchedulerView.vue"),
    },
    {
      path: "/settings",
      name: "settings",
      component: () => import("@/views/SettingsView.vue"),
    },
  ],
});

export default router;
