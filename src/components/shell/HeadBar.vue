<script setup lang="ts">
import { useNavigationHistory } from '@/composables/useNavigationHistory'
import WindowControls from './WindowControls.vue'

const { canGoBack, canGoForward, goBack, goForward } = useNavigationHistory()
</script>

<template>
  <header class="headbar">
    <div class="headbar-start">
      <div class="history-controls" role="group" aria-label="История навигации">
        <button
          type="button"
          class="history-btn"
          :disabled="!canGoBack"
          aria-label="Назад"
          title="Назад"
          @click="goBack"
        >
          <img src="../../assets/icons/stylized/ArrowAltLeft-Stylized.svg" alt="" />
        </button>
        <button
          type="button"
          class="history-btn"
          :disabled="!canGoForward"
          aria-label="Вперёд"
          title="Вперёд"
          @click="goForward"
        >
          <img src="../../assets/icons/stylized/ArrowAltRight-Stylized.svg" alt="" />
        </button>
      </div>

      <!-- Сюда страницы будут телепортировать свои контролы (поиск, табы) -->
      <div id="headbar-content-outlet" class="headbar-left"></div>
    </div>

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

.headbar-start {
  display: flex;
  align-items: center;
  gap: 12px;
  flex: 1;
  min-width: 0;
}

.history-controls {
  display: flex;
  align-items: center;
  gap: 8px;
  height: 48px;
  padding: 0;
  background-color: var(--color-surface-soft);
  border-radius: var(--radius-default);
  -webkit-app-region: no-drag;
  flex-shrink: 0;
}

.history-btn {
  display: flex;
  align-items: center;
  justify-content: center;
  width: 40px;
  height: 48px;
  background: transparent;
  border: none;
  border-radius: var(--radius-default);
  color: var(--color-text-default);
  cursor: pointer;
  transition: background-color 0.15s ease, opacity 0.15s ease;
}

.history-btn:hover:not(:disabled) {
  background-color: var(--color-surface-medium);
}

.history-btn:disabled {
  opacity: 0.2;
  cursor: default;
}

.history-btn img {
  width: 22px;
  height: 22px;
  display: block;
}

.headbar-left {
  display: flex;
  align-items: center;
  flex: 1;
  min-width: 0;
}
</style>