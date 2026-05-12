<script setup lang="ts">
import { computed, onMounted, ref } from "vue";
import { RouterLink, useRoute, useRouter } from "vue-router";
import { invoke } from "@tauri-apps/api/core";
import ServiceLogo from "../components/ServiceLogo.vue";
import { defaultServicesConfig } from "../data/defaultServices";
import type { ServiceConfig, ServicesConfigFile } from "../types/service";

const router = useRouter();
const route = useRoute();
const config = ref<ServicesConfigFile>(structuredClone(defaultServicesConfig));
const configPath = ref("");
const isLoading = ref(false);
const isSaving = ref(false);
const feedback = ref("");
const errorMessage = ref("");

const currentServiceId = computed(() => String(route.params.serviceId ?? ""));

const currentService = computed(() =>
  config.value.services.find((service) => service.id === currentServiceId.value),
);

const defaultCurrentService = computed(() =>
  defaultServicesConfig.services.find((service) => service.id === currentServiceId.value),
);

const loadConfig = async () => {
  isLoading.value = true;
  errorMessage.value = "";
  feedback.value = "";

  try {
    const [loadedConfig, loadedPath] = await Promise.all([
      invoke<ServicesConfigFile>("load_services_config"),
      invoke<string>("get_services_config_path"),
    ]);

    config.value = loadedConfig;
    configPath.value = loadedPath;
  } catch (error) {
    errorMessage.value = String(error);
  } finally {
    isLoading.value = false;
  }
};

const saveConfig = async () => {
  isSaving.value = true;
  errorMessage.value = "";
  feedback.value = "";

  try {
    config.value = await invoke<ServicesConfigFile>("save_services_config", {
      config: config.value,
    });
    feedback.value = "配置已保存";
    window.dispatchEvent(new CustomEvent("refresh-service-statuses"));
    await router.push({ name: "dashboard" });
  } catch (error) {
    errorMessage.value = String(error);
  } finally {
    isSaving.value = false;
  }
};

const resetToBaseConfig = () => {
  if (!defaultCurrentService.value) {
    return;
  }

  config.value = {
    ...config.value,
    services: config.value.services.map((service) =>
      service.id === currentServiceId.value ? structuredClone(defaultCurrentService.value!) : service,
    ),
  };
  feedback.value = "已恢复为基础配置，保存后生效";
  errorMessage.value = "";
};

const serviceTitle = (service: ServiceConfig) => `${service.name} 配置`;

onMounted(() => {
  void loadConfig();
});
</script>

<template>
  <section class="config-page">
    <div class="page-toolbar">
      <RouterLink class="ghost-button route-back-button" :to="{ name: 'dashboard' }">返回首页</RouterLink>
    </div>

    <div class="panel config-panel">
      <div class="panel-header">
        <div>
          <h2>{{ currentService ? serviceTitle(currentService) : "服务配置" }}</h2>
          <p class="panel-subtitle">每个服务单独配置，自定义内容保存到当前用户目录。</p>
        </div>
        <div class="config-header-actions">
          <button
            class="action-button"
            type="button"
            :disabled="isLoading || isSaving || !currentService"
            @click="resetToBaseConfig"
          >
            恢复基础配置
          </button>
          <RouterLink class="action-button" :to="{ name: 'dashboard' }">取消</RouterLink>
          <button
            class="action-button action-primary"
            type="button"
            :disabled="isSaving || isLoading || !currentService"
            @click="saveConfig"
          >
            {{ isSaving ? "保存中..." : "保存配置" }}
          </button>
        </div>
      </div>

      <p v-if="errorMessage" class="config-feedback config-feedback-error">
        {{ errorMessage }}
      </p>
      <p v-else class="config-feedback">
        <span>{{ feedback || (isLoading ? "正在读取配置..." : "修改后保存即可生效") }}</span>
        <span v-if="configPath">配置文件：{{ configPath }}</span>
      </p>

      <section v-if="currentService" class="config-section config-section-single">
        <h3>
          <ServiceLogo :service-id="currentService.id" :service-name="currentService.name" size="sm" />
          {{ currentService.name }} ({{ currentService.id }})
        </h3>

        <label>
          服务名称
          <input v-model.trim="currentService.name" type="text" />
        </label>

        <label>
          主机
          <input v-model.trim="currentService.host" type="text" />
        </label>

        <label>
          端口
          <input v-model.number="currentService.port" min="1" max="65535" type="number" />
        </label>

        <label>
          进程关键字
          <input v-model.trim="currentService.processKeyword" type="text" />
        </label>

        <label>
          工作目录
          <input v-model.trim="currentService.workingDirectory" type="text" placeholder="可留空；Nacos 建议填安装目录" />
        </label>

        <label>
          启动命令
          <textarea v-model.trim="currentService.startCommand" spellcheck="false"></textarea>
        </label>

        <label>
          停止命令
          <textarea v-model.trim="currentService.stopCommand" spellcheck="false"></textarea>
        </label>

        <label>
          重启命令
          <textarea v-model.trim="currentService.restartCommand" spellcheck="false"></textarea>
        </label>

        <label>
          超时秒数
          <input v-model.number="currentService.timeoutSeconds" min="1" type="number" />
        </label>
      </section>

      <p v-else class="config-feedback config-feedback-error">
        未找到服务配置：{{ currentServiceId }}
      </p>
    </div>

    <aside class="panel config-help">
      <h2>配置方式</h2>
      <article>
        <span>1</span>
        <div>
          <h3>基础配置</h3>
          <p>应用内置 Nacos、Redis、MySQL、Nginx 的名称、端口、进程关键字和通用命令。</p>
        </div>
      </article>
      <article>
        <span>2</span>
        <div>
          <h3>本机覆盖</h3>
          <p>点击首页对应服务的配置按钮，只修改这一个服务的安装目录和启动命令。</p>
        </div>
      </article>
      <article>
        <span>3</span>
        <div>
          <h3>分享交付</h3>
          <p>不要把个人 `services.json` 一起发给别人，让应用首次启动自动生成。</p>
        </div>
      </article>
    </aside>

  </section>
</template>
