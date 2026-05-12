<script setup lang="ts">
import { RouterView } from "vue-router";
import AppHeader from "./components/AppHeader.vue";
</script>

<template>
  <div class="app-shell">
    <AppHeader />

    <main class="page-frame">
      <RouterView />
    </main>
  </div>
</template>
