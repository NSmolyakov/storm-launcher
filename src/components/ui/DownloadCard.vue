<script setup lang="ts">
import { computed } from 'vue'
import basketIcon from '@/assets/icons/stylized/Basket-Stylized.svg'
import type { DownloadStatus } from '@/types/downloads'

interface Props {
  progress?: number
  title: string
  meta?: string
  date?: string
  subtitle?: string
  sizeLabel?: string
  status?: DownloadStatus
}

const props = withDefaults(defineProps<Props>(), {
  progress: 0,
  title: '',
  meta: '',
  date: '',
  subtitle: '',
  sizeLabel: '',
  status: 'queued',
})

const emit = defineEmits<{
  (e: 'remove'): void
}>()

const removeLabel = computed(() =>
  props.status === 'completed' ? 'Удалить из списка' : 'Отменить загрузку'
)

const clampedProgress = computed(() => {
  const value = Number.isFinite(props.progress) ? props.progress : 0
  return Math.max(0, Math.min(100, value))
})

const formattedPercent = computed(
  () => `${String(Math.round(clampedProgress.value)).padStart(2, '0')}%`
)

const formattedMeta = computed(() => {
  if (props.meta) return props.meta
  return [props.subtitle || props.date, props.sizeLabel]
    .filter((part) => Boolean(part && part.trim().length > 0))
    .join(' | ')
})
</script>

<template>
  <div
    class="download-card"
    :class="{
      'is-paused': status === 'paused',
      'is-queued': status === 'queued',
    }"
  >
    <div class="download-content">
      <!-- Проценты слева -->
      <div class="download-percent">
        {{ formattedPercent }}
      </div>

      <!-- Текстовая информация -->
      <div class="download-info">
        <h3 class="download-title">{{ title }}</h3>
        <p v-if="formattedMeta" class="download-meta">{{ formattedMeta }}</p>
      </div>

      <!-- Кнопка удаления / отмены -->
      <button
        type="button"
        class="download-remove-btn"
        :title="removeLabel"
        :aria-label="removeLabel"
        @click="emit('remove')"
      >
        <img class="download-remove-icon" :src="basketIcon" alt="" />
      </button>
    </div>

    <!-- Линия прогресса внизу карточки -->
    <div class="progress-track">
      <div
        class="progress-bar"
        :style="{ width: `${clampedProgress}%` }"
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
  min-width: 0;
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
  min-width: 108px;
  flex-shrink: 0;
}

/* Инфо-блок */
.download-info {
  display: flex;
  flex-direction: column;
  gap: 4px;
  flex: 1;
  min-width: 0;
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
  line-height: var(--line-height-body-small);
  color: var(--color-text-secondary);
  white-space: nowrap;
  overflow: hidden;
  text-overflow: ellipsis;
}

/* Кнопка удаления / отмены */
.download-remove-btn {
  display: inline-flex;
  align-items: center;
  justify-content: center;
  flex-shrink: 0;
  width: 32px;
  height: 32px;
  padding: 4px;
  background: transparent;
  border: none;
  border-radius: var(--radius-default);
  cursor: pointer;
  transition: opacity 0.15s ease, background-color 0.15s ease;
}

.download-remove-btn:hover {
  background-color: rgba(255, 255, 255, 0.08);
}

.download-remove-icon {
  width: 24px;
  height: 24px;
  object-fit: contain;
  display: block;
}

/* Прогресс-бар на нижней границе */
.progress-track {
  position: absolute;
  bottom: 0;
  left: 0;
  width: 100%;
  height: 3px;
  background-color: rgba(255, 255, 255, 0.18);
}

.progress-bar {
  height: 100%;
  background-color: var(--color-surface-accent);
  transition: width 0.3s ease, background-color 0.2s ease;
}

.download-card.is-paused .progress-bar {
  background-color: var(--color-surface-disabled);
}

.download-card.is-queued .progress-bar {
  background-color: transparent;
}
</style>
