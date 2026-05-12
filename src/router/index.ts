import { createRouter, createWebHashHistory } from "vue-router";
import ConfigView from "../views/ConfigView.vue";
import DashboardView from "../views/DashboardView.vue";

export const router = createRouter({
  history: createWebHashHistory(),
  routes: [
    {
      path: "/",
      name: "dashboard",
      component: DashboardView,
    },
    {
      path: "/config",
      name: "config",
      redirect: { name: "service-config", params: { serviceId: "nacos" } },
    },
    {
      path: "/config/:serviceId",
      name: "service-config",
      component: ConfigView,
    },
  ],
});
