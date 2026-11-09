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
  height: 96px;
  padding: 24px 24px 16px 24px;
  gap: 16px;
  background-color: transparent;
  -webkit-app-region: drag;
  box-sizing: border-box;
  flex-shrink: 0;
}

.headbar-left {
  display: flex;
  align-items: center;
  flex: 1;
}
</style>