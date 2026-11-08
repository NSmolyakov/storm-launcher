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
      <img src="@/assets/icons/system/minimize.svg" alt="minimize" />
    </button>
    <button class="control-btn maximize" @click="toggleMaximizeWindow" title="Развернуть">
      <img src="@/assets/icons/system/maximize.svg" alt="maximize" />
    </button>
    <button class="control-btn close" @click="closeWindow" title="Закрыть">
      <img src="@/assets/icons/system/close.svg" alt="close" />
    </button>
  </div>
</template>

<style scoped>
.window-controls {
  display: flex;
  align-items: center;
  background-color: var(--color-surface-soft);
  border-radius: var(--radius-default);
  -webkit-app-region: no-drag;
}

.control-btn {
  display: flex;
  align-items: center;
  justify-content: center;
  width: 40px;
  height: 48px;
  background: transparent;
  border: none;
  color: var(--color-text-secondary);
  cursor: pointer;
  transition: background-color 0.15s ease, color 0.15s ease;
}

.control-btn:hover {
  background-color: var(--color-surface-medium);
  color: var(--color-text-default);
}
.control-btn.minimize{
  border-radius: 8px 0 0 8px;
}

.control-btn.maximize{
  border-radius: 0;
}

.control-btn.close{
  border-radius: 0 8px 8px 0;
}

.control-btn.close:hover {
  background-color: rgba(239, 68, 68, 0.25);
  color: #ef4444;
}
</style>