<script setup lang="ts">
import { getCurrentWindow } from '@tauri-apps/api/window'

const appWindow = getCurrentWindow()

const minimizeWindow = () => {
  appWindow.minimize()
}

const toggleMaximizeWindow = async () => {
  const isMaximized = await appWindow.isMaximized()
  if (isMaximized) {
    appWindow.unmaximize()
  } else {
    appWindow.maximize()
  }
}

const closeWindow = () => {
  appWindow.close()
}
</script>

<template>
  <div class="window-controls">
    <button class="control-btn minimize" @click="minimizeWindow" title="Свернуть">
      <svg width="10" height="10" viewBox="0 0 10 10" fill="none">
        <path d="M1 5H9" stroke="currentColor" stroke-width="1.2" stroke-linecap="round"/>
      </svg>
    </button>
    <button class="control-btn maximize" @click="toggleMaximizeWindow" title="Развернуть">
      <svg width="10" height="10" viewBox="0 0 10 10" fill="none">
        <rect x="1.5" y="1.5" width="7" height="7" stroke="currentColor" stroke-width="1.2"/>
      </svg>
    </button>
    <button class="control-btn close" @click="closeWindow" title="Закрыть">
      <svg width="10" height="10" viewBox="0 0 10 10" fill="none">
        <path d="M1 1L9 9M9 1L1 9" stroke="currentColor" stroke-width="1.2" stroke-linecap="round"/>
      </svg>
    </button>
  </div>
</template>

<style scoped>
.window-controls {
  height: 48px;
  display: flex;
  align-items: center;
  gap: 8px;
  background-color: var(--color-surface-soft);
  border-radius: var(--radius-default);
  -webkit-app-region: no-drag;
}

.control-btn {
  display: flex;
  align-items: center;
  justify-content: center;
  width: 36px;
  height: 48px;
  background: transparent;
  border: none;
  color: var(--color-text-secondary);
  cursor: pointer;
  transition: background-color 0.15s ease, color 0.15s ease;
}

.control-btn:hover {
  background-color: var(--color-surface-soft);
  color: var(--color-text-default);
}

.control-btn.close:hover {
  background-color: rgba(239, 68, 68, 0.15);
  color: #ef4444;
}
</style>