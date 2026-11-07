<script setup lang="ts">
import { ref, onMounted, onUnmounted } from 'vue'
import { getCurrentWindow } from '@tauri-apps/api/window'

const appWindow = getCurrentWindow()
const isMaximized = ref(false)

const checkMaximized = async () => {
  try {
    isMaximized.value = await appWindow.isMaximized()
  } catch (e) {
    console.error("Не удалось проверить статус окна:", e)
  }
}

let unlistenResize: (() => void) | undefined

onMounted(async () => {
  await checkMaximized()
  // Подписываемся на изменение размера окна системой
  unlistenResize = await appWindow.onResized(async () => {
    await checkMaximized()
  })
})

onUnmounted(() => {
  if (unlistenResize) unlistenResize()
})

const minimize = async () => {
  await appWindow.minimize()
}

const toggleMaximize = async () => {
  await appWindow.toggleMaximize()
  // Сразу обновляем состояние после вызова
  await checkMaximized()
}

const close = async () => {
  await appWindow.close()
}
</script>

<template>
  <header class="titlebar" data-tauri-drag-region>
    <!-- Брендинг / Заголовок приложения -->
    <div class="titlebar-brand" data-tauri-drag-region>
      <div class="logo-icon" data-tauri-drag-region>⚡</div>
      <span class="app-name" data-tauri-drag-region>Storm Launcher</span>
    </div>

    <!-- Кнопки управления окном -->
    <div class="window-controls">
      <button
          class="control-btn"
          title="Свернуть"
          @click="minimize"
      >
        <svg width="12" height="12" viewBox="0 0 12 12">
          <rect x="2" y="5.5" width="8" height="1" fill="currentColor" />
        </svg>
      </button>

      <button
          class="control-btn"
          :title="isMaximized ? 'Восстановить' : 'Развернуть'"
          @click="toggleMaximize"
      >
        <svg v-if="!isMaximized" width="12" height="12" viewBox="0 0 12 12">
          <rect x="2.5" y="2.5" width="7" height="7" stroke="currentColor" fill="none" stroke-width="1" />
        </svg>
        <svg v-else width="12" height="12" viewBox="0 0 12 12">
          <rect x="2.5" y="4.5" width="5" height="5" stroke="currentColor" fill="none" stroke-width="1" />
          <path d="M4.5 2.5 H9.5 V7.5" stroke="currentColor" fill="none" stroke-width="1" />
        </svg>
      </button>

      <button
          class="control-btn close-btn"
          title="Закрыть"
          @click="close"
      >
        <svg width="12" height="12" viewBox="0 0 12 12">
          <path d="M2.5 2.5 L9.5 9.5 M9.5 2.5 L2.5 9.5" stroke="currentColor" stroke-width="1.2" stroke-linecap="round" />
        </svg>
      </button>
    </div>
  </header>
</template>

<style scoped>
.titlebar {
  height: 36px;
  width: 100%;
  background-color: rgba(13, 15, 18, 0.85);
  backdrop-filter: blur(12px);
  -webkit-backdrop-filter: blur(12px);
  border-bottom: 1px solid rgba(255, 255, 255, 0.06);
  display: flex;
  justify-content: space-between;
  align-items: center;
  padding-left: 16px;
  flex-shrink: 0;
  user-select: none;
  z-index: 1000;
}

.titlebar-brand {
  display: flex;
  align-items: center;
  gap: 8px;
  font-size: 13px;
  font-weight: 600;
  color: var(--color-text-secondary);
}

.logo-icon {
  font-size: 14px;
}

.app-name {
  letter-spacing: 0.3px;
}

.window-controls {
  display: flex;
  height: 100%;
}

.control-btn {
  width: 44px;
  height: 100%;
  background: transparent;
  border: none;
  color: var(--color-text-secondary);
  display: flex;
  align-items: center;
  justify-content: center;
  cursor: pointer;
  transition: background-color 0.15s ease, color 0.15s ease;
}

.control-btn:hover {
  background-color: rgba(255, 255, 255, 0.08);
  color: var(--color-text-default);
}

.close-btn:hover {
  background-color: #ed4245;
  color: #ffffff;
}
</style>