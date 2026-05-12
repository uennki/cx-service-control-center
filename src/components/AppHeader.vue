<script setup lang="ts">
import { ref } from "vue";
import { invoke } from "@tauri-apps/api/core";
import appIcon from "../assets/app-icon.png";
import configIconMarkup from "../assets/icons/config.svg?raw";
import refreshIconMarkup from "../assets/icons/refresh.svg?raw";
import {
  isDashboardRefreshActive,
  isRefreshingStatuses,
  triggerDashboardRefreshStatuses,
} from "../lib/dashboardRefresh";

const isOpeningConfig = ref(false);

const onRefreshStatuses = () => {
  void triggerDashboardRefreshStatuses();
};

const openConfigFile = async () => {
  if (isOpeningConfig.value) {
    return;
  }

  isOpeningConfig.value = true;

  try {
    await invoke("open_services_config_file");
  } catch (error) {
    window.alert(`打开配置文件失败：${String(error)}`);
  } finally {
    isOpeningConfig.value = false;
  }
};
</script>

<template>
  <header class="app-header">
    <div class="brand-block">
      <img class="app-logo" :src="appIcon" alt="Service Control Center" />
      <div>
        <h1>Service Control Center</h1>
        <p class="subtitle">本机服务管理： Nacos / Redis / MySQL / Nginx</p>
      </div>
    </div>

    <div class="header-actions">
      <button
        class="action-button action-outline-primary"
        type="button"
        title="重新读取配置并刷新各服务运行状态"
        :disabled="!isDashboardRefreshActive || isRefreshingStatuses"
        @click="onRefreshStatuses"
      >
        <span class="button-symbol header-action-icon" aria-hidden="true" v-html="refreshIconMarkup"></span>
        {{ isRefreshingStatuses ? "刷新中..." : "刷新" }}
      </button>
      <button
        class="action-button action-outline-primary"
        type="button"
        title="打开统一服务配置文件"
        :disabled="isOpeningConfig"
        @click="openConfigFile"
      >
        <span class="button-symbol header-action-icon" aria-hidden="true" v-html="configIconMarkup"></span>
        {{ isOpeningConfig ? "打开中..." : "配置" }}
      </button>
    </div>
  </header>
</template>
