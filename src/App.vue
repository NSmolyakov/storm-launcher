<script setup lang="ts">
import Titlebar from './components/shell/Titlebar.vue'
import Sidebar from './components/shell/Sidebar.vue'
</script>

<template>
  <div id="app">
    <!-- Кастомный верхний бар для управления окном -->
    <Titlebar />

    <!-- Основное рабочее пространство приложения -->
    <div class="app-body">
      <Sidebar />

      <main class="main-content">
        <router-view />
      </main>
    </div>

    <!-- Контейнер для всплывающих уведомлений (снакбаров) на слое 100 -->
    <div id="snackbar-container"></div>
  </div>
</template>

<style scoped>
/* Только локальная структура самого корневого контейнера */
#app {
  width: 100vw;
  height: 100vh;
  background-color: var(--color-surface-default);
  color: var(--color-text-default);
  overflow: hidden;
  display: flex;
  flex-direction: column;
}

.app-body {
  display: flex;
  flex: 1;
  height: calc(100vh - var(--titlebar-height));
  position: relative;
  overflow: hidden;
}

.main-content {
  flex: 1;
  height: 100%;
  overflow: hidden;
  position: relative;
  background-color: var(--color-surface-default);
}

/* Контейнер снакбаров (фиксированный слой выше потока) */
#snackbar-container {
  position: absolute;
  bottom: 24px;
  right: 24px;
  z-index: 100;
  display: flex;
  flex-direction: column;
  gap: 8px;
  pointer-events: none;
}
</style>