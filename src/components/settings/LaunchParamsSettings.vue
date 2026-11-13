<script setup lang="ts">
import { ref } from 'vue'

// Локальное состояние для чекбоксов (пока заглушки)
const launchOnStartup = ref(true)
const startMinimized = ref(false)
</script>

<template>
  <div class="settings-section">
    <div class="settings-group">

      <label class="checkbox-label">
        <input
            type="checkbox"
            v-model="launchOnStartup"
            class="custom-checkbox"
        />
        <span class="checkbox-text">Запускать лаунчер при запуске системы</span>
      </label>

      <label class="checkbox-label">
        <input
            type="checkbox"
            v-model="startMinimized"
            class="custom-checkbox"
        />
        <span class="checkbox-text">Запускать в свёрнутом виде</span>
      </label>

    </div>
  </div>
</template>

<style scoped>
.settings-section {
  display: flex;
  flex-direction: column;
  gap: 24px;
}

.settings-group {
  display: flex;
  flex-direction: column;
  gap: 16px;
}

.checkbox-label {
  display: flex;
  align-items: center;
  gap: 12px;
  cursor: pointer;
  user-select: none;
}

/* Стилизация чекбокса под тёмную тему лаунчера */
.custom-checkbox {
  appearance: none;
  width: 20px;
  height: 20px;
  border: 2px solid rgba(255, 255, 255, 0.2);
  border-radius: 4px;
  background: transparent;
  cursor: pointer;
  display: flex;
  align-items: center;
  justify-content: center;
  transition: all 0.2s ease;
}

.custom-checkbox:hover {
  border-color: rgba(255, 255, 255, 0.4);
}

.custom-checkbox:checked {
  background-color: #3b82f6; /* Акцентный синий цвет лаунчера */
  border-color: #3b82f6;
  background-image: url("data:image/svg+xml,%3Csvg xmlns='http://www.w3.org/2000/svg' viewBox='0 0 24 24' fill='none' stroke='white' stroke-width='3' stroke-linecap='round' stroke-linejoin='round'%3E%3Cpolyline points='20 6 9 17 4 12'%3E%3C/polyline%3E%3C/svg%3E");
  background-size: 14px;
  background-position: center;
  background-repeat: no-repeat;
}

.checkbox-text {
  font-size: 14px;
  color: var(--color-text-default, #ffffff);
}
</style>