<script setup lang="ts">
import { ref } from 'vue'
import Titlebar from './components/shell/Titlebar.vue'
import Sidebar from './components/shell/Sidebar.vue'

// Глобальный фоновый арт (для деталок игр или кастомных тем)
const currentBackground = ref<string | null>(null)
</script>

<template>
  <div class="app-layout">
    <!-- Слой 1: Глобальный размытый арт на заднем фоне -->
    <div v-if="currentBackground" class="global-hero-backdrop">
      <div
          class="backdrop-image"
          :style="{ backgroundImage: `url(${currentBackground})` }"
      ></div>
      <div class="backdrop-gradient"></div>
    </div>

    <!-- Слой 2: Верхняя панель (Titlebar-островок) -->
    <Titlebar />

    <!-- Слой 3: Основной каркас (Сайдбар + Контент) -->
    <div class="app-body">
      <!-- Сайдбар фиксированной ширины -->
      <Sidebar />

      <!-- Контентная зона (Библиотека, Загрузки и т.д.) -->
      <main class="main-content">
        <router-view />
      </main>
    </div>

    <!-- Слой 4: Контейнер для снакбаров (Snackbar host в правом нижнем углу) -->
    <div id="snackbar-container" class="snackbar-container"></div>
  </div>
</template>

<style scoped>
.app-layout {
  position: relative;
  display: flex;
  flex-direction: column;
  height: 100vh;
  width: 100vw;
  overflow: hidden;
  background-color: var(--color-frame-default);
}

/* Глобальный фоновый слой с размытием арта */
.global-hero-backdrop {
  position: absolute;
  inset: 0;
  overflow: hidden;
  z-index: 0;
  pointer-events: none;
}

.backdrop-image {
  width: 100%;
  height: 100%;
  background-size: cover;
  background-position: center;
  filter: blur(48px) saturate(1.2);
  transform: scale(1.1);
  opacity: 0.35;
}

.backdrop-gradient {
  position: absolute;
  inset: 0;
  background: linear-gradient(
      to bottom,
      rgba(13, 15, 18, 0.4) 0%,
      var(--color-frame-default) 100%
  );
}

/* Основной слой под Titlebar */
.app-body {
  position: relative;
  z-index: 1;
  display: flex;
  flex: 1;
  overflow: hidden;
}

/* Контентная область на всю оставшуюся ширину */
.main-content {
  flex: 1;
  overflow-y: auto;
  position: relative;
}

/* Контейнер для всплывающих Snackbar */
.snackbar-container {
  position: absolute;
  bottom: 20px;
  right: 20px;
  display: flex;
  flex-direction: column-reverse; /* Новые снакбары будут появляться снизу */
  gap: 10px;
  z-index: 100;
  pointer-events: none;
}
</style>