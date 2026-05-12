<script setup lang="ts">
import { computed, onMounted, onUnmounted, ref } from "vue";
import { invoke } from "@tauri-apps/api/core";
import ServiceCard from "../components/ServiceCard.vue";
import StatCard from "../components/StatCard.vue";
import { defaultServicesConfig, defaultStatusSnapshots } from "../data/defaultServices";
import {
  attachDashboardRefreshStatuses,
  detachDashboardRefreshStatuses,
  isRefreshingStatuses,
} from "../lib/dashboardRefresh";
import type {
  CommandResult,
  ExecuteCommandRequest,
  OperationType,
  ServiceConfig,
  ServicesConfigFile,
  ServiceStatusSnapshot,
} from "../types/service";

interface ServiceCardViewModel {
  config: ServiceConfig;
  status: ServiceStatusSnapshot;
}

const servicesConfig = ref<ServicesConfigFile>(structuredClone(defaultServicesConfig));
const statusSnapshots = ref<ServiceStatusSnapshot[]>(structuredClone(defaultStatusSnapshots));
const configPath = ref("");
const configPathCopyDone = ref(false);
let configPathCopyTimer: ReturnType<typeof setTimeout> | null = null;
const refreshError = ref("");
const operationMessage = ref("");
const operatingServiceIds = ref(new Set<string>());
const latestOperationTokens = new Map<string, number>();
let operationTokenSeed = 0;

const statusByServiceId = computed(
  () => new Map(statusSnapshots.value.map((snapshot) => [snapshot.serviceId, snapshot])),
);

const serviceCards = computed<ServiceCardViewModel[]>(() =>
  [...servicesConfig.value.services]
    .sort((left, right) => left.displayOrder - right.displayOrder)
    .map((config) => ({
      config,
      status: statusByServiceId.value.get(config.id) ?? {
        serviceId: config.id,
        status: "checking",
        processMatched: false,
        portListening: false,
        checkedAt: new Date().toISOString(),
        message: "等待状态刷新",
      },
    })),
);

const statCards = computed(() => {
  const statusCounts = statusSnapshots.value.reduce(
    (counts, snapshot) => {
      counts[snapshot.status] += 1;
      return counts;
    },
    {
      running: 0,
      stopped: 0,
      error: 0,
      checking: 0,
    },
  );

  return [
    { label: "总服务", value: servicesConfig.value.services.length, tone: "total" as const },
    { label: "运行中", value: statusCounts.running, tone: "running" as const },
    { label: "已停止", value: statusCounts.stopped, tone: "stopped" as const },
  ];
});

const loadServicesConfig = async () => {
  const [loadedConfig, loadedConfigPath] = await Promise.all([
    invoke<ServicesConfigFile>("load_services_config"),
    invoke<string>("get_services_config_path"),
  ]);

  servicesConfig.value = loadedConfig;
  configPath.value = loadedConfigPath;
};

const refreshStatuses = async () => {
  isRefreshingStatuses.value = true;
  refreshError.value = "";

  try {
    await loadServicesConfig();
    const refreshedStatuses = await invoke<ServiceStatusSnapshot[]>("refresh_service_statuses");

    statusSnapshots.value = refreshedStatuses.map((snapshot) =>
      operatingServiceIds.value.has(snapshot.serviceId) ? checkingStatus(snapshot.serviceId) : snapshot,
    );
  } catch (error) {
    refreshError.value = String(error);
    statusSnapshots.value = structuredClone(defaultStatusSnapshots);
  } finally {
    isRefreshingStatuses.value = false;
  }
};

const refreshStatusesAfterOperation = async () => {
  try {
    statusSnapshots.value = await invoke<ServiceStatusSnapshot[]>("refresh_service_statuses");
  } catch (error) {
    refreshError.value = String(error);
  }
};

const operateService = async (
  service: ServiceConfig,
  operation: Extract<OperationType, "start" | "stop">,
) => {
  if (operatingServiceIds.value.has(service.id)) {
    return;
  }

  const token = ++operationTokenSeed;
  latestOperationTokens.set(service.id, token);
  setServiceOperating(service.id, true);
  setServiceStatus(checkingStatus(service.id, `${operationLabel[operation]}执行中`));
  operationMessage.value = `${service.name} ${operationLabel[operation]}执行中...`;
  refreshError.value = "";

  const request: ExecuteCommandRequest = {
    command: commandForOperation(service, operation),
    workingDirectory: service.workingDirectory,
    timeoutSeconds: service.timeoutSeconds,
  };

  try {
    const commandResult = await invoke<CommandResult>("execute_command", { request });

    if (latestOperationTokens.get(service.id) !== token) {
      return;
    }

    operationMessage.value = commandResult.success
      ? `${service.name} ${operationLabel[operation]}命令已执行`
      : `${service.name} ${operationLabel[operation]}失败：${commandResult.stderr || commandResult.stdout}`;
  } catch (error) {
    if (latestOperationTokens.get(service.id) !== token) {
      return;
    }

    operationMessage.value = "";
    refreshError.value = String(error);
  } finally {
    if (latestOperationTokens.get(service.id) === token) {
      setServiceOperating(service.id, false);
      await refreshStatusesAfterOperation();
    }
  }
};

const commandForOperation = (
  service: ServiceConfig,
  operation: Extract<OperationType, "start" | "stop">,
) => {
  const commandByOperation = {
    start: service.startCommand,
    stop: service.stopCommand,
  };

  return commandByOperation[operation];
};

const setServiceOperating = (serviceId: string, isOperating: boolean) => {
  const next = new Set(operatingServiceIds.value);

  if (isOperating) {
    next.add(serviceId);
  } else {
    next.delete(serviceId);
  }

  operatingServiceIds.value = next;
};

const setServiceStatus = (snapshot: ServiceStatusSnapshot) => {
  const snapshots = [...statusSnapshots.value];
  const existingIndex = snapshots.findIndex((item) => item.serviceId === snapshot.serviceId);

  if (existingIndex >= 0) {
    snapshots.splice(existingIndex, 1, snapshot);
  } else {
    snapshots.push(snapshot);
  }

  statusSnapshots.value = snapshots;
};

const checkingStatus = (serviceId: string, message = "正在操作服务") => ({
  serviceId,
  status: "checking" as const,
  processMatched: false,
  portListening: false,
  checkedAt: new Date().toISOString(),
  message,
});

const operationLabel: Record<Extract<OperationType, "start" | "stop">, string> = {
  start: "启动",
  stop: "停止",
};

const copyConfigPath = async () => {
  const path = configPath.value.trim();

  if (!path) {
    return;
  }

  try {
    const terminalLine = `open ${JSON.stringify(path)}`;
    await navigator.clipboard.writeText(terminalLine);

    if (configPathCopyTimer) {
      clearTimeout(configPathCopyTimer);
    }

    configPathCopyDone.value = true;
    configPathCopyTimer = setTimeout(() => {
      configPathCopyDone.value = false;
      configPathCopyTimer = null;
    }, 1500);
  } catch {
    window.alert("复制失败，可在终端手动执行：open \"配置文件完整路径\"（路径须用引号包裹）。");
  }
};

const handleGlobalRefresh = () => {
  void refreshStatuses();
};

onMounted(() => {
  attachDashboardRefreshStatuses(refreshStatuses);
  window.addEventListener("refresh-service-statuses", handleGlobalRefresh);
  void refreshStatuses();
});

onUnmounted(() => {
  if (configPathCopyTimer) {
    clearTimeout(configPathCopyTimer);
    configPathCopyTimer = null;
  }

  detachDashboardRefreshStatuses();
  window.removeEventListener("refresh-service-statuses", handleGlobalRefresh);
});
</script>

<template>
  <section class="view-stack">
    <div class="stat-grid">
      <StatCard
        v-for="stat in statCards"
        :key="stat.label"
        :label="stat.label"
        :value="stat.value"
        :tone="stat.tone"
      />
    </div>

    <div class="dashboard-config-path">
      <span>配置文件路径</span>
      <code>{{ configPath || "读取中..." }}</code>
      <button
        class="dashboard-config-path-copy"
        type="button"
        :disabled="!configPath"
        @click="copyConfigPath"
      >
        {{ configPathCopyDone ? "已复制" : "复制命令" }}
      </button>
    </div>

    <div v-if="refreshError || operationMessage" class="dashboard-message-row">
      <p v-if="refreshError" class="config-feedback config-feedback-error">
        状态刷新失败：{{ refreshError }}
      </p>
      <p v-else class="config-feedback">
        {{ operationMessage }}
      </p>
    </div>

    <div class="service-list">
      <ServiceCard
        v-for="service in serviceCards"
        :key="service.config.id"
        :service="service.config"
        :status="service.status"
        :is-operating="operatingServiceIds.has(service.config.id)"
        @operate="operateService(service.config, $event)"
      />
    </div>
  </section>
</template>
