<script setup lang="ts">
interface Props {
  progress?: number // Процент загрузки от 0 до 100
  title: string     // Название, например: "Proton CachyOS latest"
  meta: string      // Метаинформация, например: "27.10.2026 | 1.7 GB"
}

withDefaults(defineProps<Props>(), {
  progress: 0,
  title: '',
  meta: ''
})
</script>

<template>
  <div class="download-card">
    <div class="download-content">
      <!-- Проценты слева -->
      <div class="download-percent">
        {{ String(progress).padStart(2, '0') }}%
      </div>

      <!-- Текстовая информация -->
      <div class="download-info">
        <h3 class="download-title">{{ title }}</h3>
        <p class="download-meta">{{ meta }}</p>
      </div>
    </div>

    <!-- Линия прогресса внизу карточки -->
    <div class="progress-track">
      <div
          class="progress-bar"
          :style="{ width: `${Math.max(0, Math.min(100, progress))}%` }"
      ></div>
    </div>
  </div>
</template>

<style scoped>
.download-card {
  position: relative;
  display: flex;
  flex-direction: column;
  justify-content: center;
  width: 100%;
  height: 90px;
  padding: 0 20px;
  background-color: var(--color-surface-medium);
  border-radius: var(--radius-default, 8px);
  box-sizing: border-box;
  overflow: hidden;
  user-select: none;
}

.download-content {
  display: flex;
  align-items: center;
  gap: 24px;
  width: 100%;
  z-index: 1;
}

/* Крупный процент выполнения */
.download-percent {
  font-size: 56px;
  line-height: 56px;
  font-weight: 400;
  letter-spacing: 1px;
  color: var(--color-text-default);
  font-variant-numeric: tabular-nums;
  min-width: 80px;
}

/* Инфо-блок */
.download-info {
  display: flex;
  flex-direction: column;
  gap: 4px;
  flex: 1;
  overflow: hidden;
}

.download-title {
  color: var(--color-text-default);
  white-space: nowrap;
  overflow: hidden;
  text-overflow: ellipsis;
}

.download-meta {
  font-size: var(--font-size-body-small);
  color: var(--color-text-secondary);
  white-space: nowrap;
  overflow: hidden;
  text-overflow: ellipsis;
}

/* Прогресс-бар на нижней границе */
.progress-track {
  position: absolute;
  bottom: 0;
  left: 0;
  width: 100%;
  height: 3px;
  background-color: transparent;
}

.progress-bar {
  height: 100%;
  background-color: var(--color-surface-accent, #3b82f6);
  transition: width 0.3s ease;
}
</style>