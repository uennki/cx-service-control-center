<script setup lang="ts">
import { computed } from "vue";
import runningIconMarkup from "../assets/icons/running.svg?raw";
import servicesIconMarkup from "../assets/icons/services.svg?raw";
import stoppedIconMarkup from "../assets/icons/stopped.svg?raw";

const props = defineProps<{
  label: string;
  value: number;
  tone: "total" | "running" | "error" | "stopped";
}>();

const iconMarkup = computed(() => {
  switch (props.tone) {
    case "running":
      return runningIconMarkup;
    case "stopped":
      return stoppedIconMarkup;
    case "error":
      return runningIconMarkup;
    default:
      return servicesIconMarkup;
  }
});
</script>

<template>
  <article class="stat-card" :class="`stat-card-${tone}`">
    <div class="stat-icon">
      <span class="stat-icon-mark" aria-hidden="true" v-html="iconMarkup"></span>
    </div>
    <div>
      <p>{{ label }}</p>
      <strong>{{ value }}</strong>
    </div>
  </article>
</template>
