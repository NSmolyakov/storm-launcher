<script setup lang="ts">
import WindowControls from './WindowControls.vue'
</script>

<template>
  <header class="headbar">
    <!-- Сюда страницы будут телепортировать свои контролы (поиск, табы) -->
    <div id="headbar-content-outlet" class="headbar-left"></div>

    <!-- Системные контролы окна (справа) всегда на месте -->
    <WindowControls />
  </header>
</template>

<style scoped>
.headbar {
  display: flex;
  align-items: center;
  justify-content: space-between;
  height: 64px;
  padding: 0 20px;
  background-color: transparent;
  -webkit-app-region: drag;
  box-sizing: border-box;
  flex-shrink: 0;
}

.headbar-left {
  display: flex;
  align-items: center;
  gap: 16px;
  flex: 1;
}
</style>