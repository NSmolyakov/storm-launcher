<script setup lang="ts">
import { ref } from 'vue'
import logoSrc from '@/assets/logos/storm-launcher.svg'
//import githubIcon from '@/assets/icons/github.svg' // Или можно использовать SVG-иконку прямо в шаблоне

// Версию можно вынести в константу или брать из package.json / Tauri
const appVersion = ref('ver. 0.0.1')
</script>

<template>
  <div class="about-section">
    <div class="about-card">
      <!-- Логотип приложения -->
      <div class="logo-container">
        <img :src="logoSrc" alt="Storm Launcher Logo" />
      </div>

      <!-- Название и версия -->
      <div class="app-info">
        <h1 class="app-name">Storm Launcher</h1>
        <p class="text-caption app-version">{{ appVersion }}</p>
      </div>

      <!-- Описание -->
      <div class="app-description" />
      <p class="text-body-medium ">
        Данная версия создана для тестирования и сбора обратной связи
      </p>
      <p class="text-body-medium">
        Разработчик: Nikolai Smolyakov
      </p>

      <!-- Ссылка на GitHub -->
      <a href="https://github.com" target="_blank" class="github-link">
          <img src="@/assets/logos/GitHub.svg" alt="GitHub" />
      </a>
    </div>
  </div>
</template>

<style scoped>
.about-section {
  display: flex;
  flex-direction: column;
  align-items: center;
  justify-content: center;
  height: 100%;
  padding: 40px 0;
  color: var(--color-text-default, #ffffff);
}

.about-card {
  display: flex;
  flex-direction: column;
  align-items: center;
  text-align: center;
  max-width: 400px;
  gap: 20px;
}

.logo-container {
  width: 64px;
  height: 64px;
}

.app-info {
  display: flex;
  flex-direction: column;
  gap: 6px;
  align-items: center;
}

.app-version {
  color: var(--color-text-secondary, #ffffff);
}

</style>