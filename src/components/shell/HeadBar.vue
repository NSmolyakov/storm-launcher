<script setup lang="ts">
import WindowControls from './WindowControls.vue'
</script>

<template>
  <header class="head-bar" data-tauri-drag-region>
    <!-- Левая/Основная часть HeadBar (сюда прокинем поиск, табы, фильтры через слоты) -->
    <div class="head-content" data-tauri-drag-region>
      <slot />
    </div>

    <!-- Правая часть: Системные контролы окна -->
    <div class="head-actions">
      <WindowControls />
    </div>
  </header>
</template>

<style scoped>
.head-bar {
  display: flex;
  align-items: center;
  justify-content: space-between;
  height: 96px;
  width: 100%;
  padding: 24px; /* Внутренние отступы 24px со всех сторон */
  background-color: transparent;
  -webkit-app-region: drag;
  box-sizing: border-box;
  flex-shrink: 0;
}

.head-content {
  display: flex;
  align-items: center;
  flex: 1;
  height: 100%;
  gap: 16px;
  overflow: hidden;
}

.head-actions {
  display: flex;
  align-items: center;
  margin-left: 16px;
  -webkit-app-region: no-drag;
}
</style>