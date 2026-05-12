<script setup lang="ts">
import type { OperationType, ServiceConfig, ServiceStatusSnapshot } from "../types/service";
import ServiceLogo from "./ServiceLogo.vue";

const props = defineProps<{
  service: ServiceConfig;
  status: ServiceStatusSnapshot;
  isOperating?: boolean;
}>();

const emit = defineEmits<{
  (event: "operate", operation: Extract<OperationType, "start" | "stop">): void;
}>();

const statusText: Record<ServiceStatusSnapshot["status"], string> = {
  running: "运行中",
  stopped: "已停止",
  error: "异常",
  checking: "检查中",
};

const processText = () => {
  if (props.status.status === "checking") {
    return "检查中";
  }

  if (props.status.processMatched && props.status.portListening) {
    return "正常";
  }

  if (!props.status.processMatched && !props.status.portListening) {
    return "未运行";
  }

  return "存在但探活失败";
};

const isServiceOn = () => props.status.status === "running";

const toggleOperation = () => {
  emit("operate", isServiceOn() ? "stop" : "start");
};
</script>

<template>
  <article class="service-card">
    <ServiceLogo :service-id="service.id" :service-name="service.name" size="md" />

    <div class="service-card-main">
      <h3>{{ service.name }}</h3>
      <p class="status-label" :class="`status-text-${status.status}`">
        <span class="status-dot" :class="`status-${status.status}`"></span>
        {{ statusText[status.status] }}
      </p>
      <div class="service-meta">
        <span>端口：{{ service.port }}</span>
        <span>进程：{{ processText() }}</span>
        <span>最近检测：10:23:12</span>
      </div>
      <p v-if="status.status === 'error'" class="inline-error">
        错误提示：{{ status.message ?? "连接失败，请检查账号或启动参数" }}
      </p>
    </div>

    <div class="service-actions" aria-label="服务操作">
      <button
        class="service-toggle"
        :class="{ 'service-toggle-on': isServiceOn(), 'service-toggle-busy': isOperating }"
        type="button"
        :aria-pressed="isServiceOn()"
        :aria-label="`${service.name}${isServiceOn() ? '停止' : '启动'}开关`"
        :disabled="isOperating || status.status === 'checking'"
        @click="toggleOperation"
      >
        <span class="service-toggle-track">
          <span class="service-toggle-thumb"></span>
        </span>
        <span class="service-toggle-label">
          {{ isOperating ? "处理中" : isServiceOn() ? "运行中" : "已停止" }}
        </span>
      </button>
    </div>
  </article>
</template>
