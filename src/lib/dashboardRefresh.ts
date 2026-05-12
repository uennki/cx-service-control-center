import { ref } from "vue";

/** 与首页「刷新状态」同步：顶栏按钮与 Dashboard 共用 */
export const isRefreshingStatuses = ref(false);

/** 当前是否在首页（已注册刷新实现）；离开首页后顶栏刷新为禁用 */
export const isDashboardRefreshActive = ref(false);

let refreshImpl: (() => Promise<void>) | null = null;

export function attachDashboardRefreshStatuses(fn: () => Promise<void>) {
  refreshImpl = fn;
  isDashboardRefreshActive.value = true;
}

export function detachDashboardRefreshStatuses() {
  refreshImpl = null;
  isDashboardRefreshActive.value = false;
}

export async function triggerDashboardRefreshStatuses() {
  if (!refreshImpl || isRefreshingStatuses.value) {
    return;
  }
  await refreshImpl();
}
