<script setup lang="ts">
import { computed } from "vue";

const props = defineProps<{
  serviceId: string;
  serviceName: string;
  size?: "sm" | "md" | "lg";
}>();

const serviceLogoSources: Record<string, string> = {
  nacos: new URL("../assets/service-logos/nacos.svg", import.meta.url).href,
  redis: new URL("../assets/service-logos/redis.svg", import.meta.url).href,
  mysql: new URL("../assets/service-logos/mysql.svg", import.meta.url).href,
  nginx: new URL("../assets/service-logos/nginx.svg", import.meta.url).href,
};

const logoSource = computed(() => serviceLogoSources[props.serviceId]);
</script>

<template>
  <div class="service-logo" :class="[`service-logo-${serviceId}`, `service-logo-${size ?? 'md'}`]">
    <img v-if="logoSource" class="service-logo-image" :src="logoSource" :alt="`${serviceName} logo`" />
    <span v-else class="service-logo-fallback">{{ serviceName.charAt(0) }}</span>
  </div>
</template>
