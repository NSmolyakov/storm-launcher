<script setup lang="ts">
import { computed } from 'vue'
import BaseEmptyState from '@/components/ui/BaseEmptyState.vue'
import DownloadCard from '@/components/ui/DownloadCard.vue'
import { useDownloads } from '@/composables/useDownloads'
import basketIcon from '@/assets/icons/stylized/Basket-Stylized.svg'
import downloadIcon from '@/assets/icons/stylized/Download-Stylized.svg'
import pauseIcon from '@/assets/icons/stylized/Pause-Stylized.svg'
import playIcon from '@/assets/icons/stylized/Play-Stylized.svg'

const {
  completedDownloads,
  activeDownload,
  queuedDownloads,
  totalDownloadsCount,
  isPaused,
  togglePauseAll,
  removeDownload,
  clearCompleted,
} = useDownloads()

const hasPendingDownloads = computed(
  () => Boolean(activeDownload.value) || queuedDownloads.value.length > 0
)
</script>

<template>
  <div class="downloads-view">
    <BaseEmptyState
      v-if="totalDownloadsCount === 0"
      title="Нет активных загрузок"
    >
      <template #icon>
        <img :src="downloadIcon" alt="" />
      </template>
    </BaseEmptyState>

    <template v-else>
      <!-- Заголовок страницы -->
      <h1>Загрузки</h1>
      <div class="section-header">
        <button
          v-if="hasPendingDownloads"
          type="button"
          class="action-control-btn"
          @click="togglePauseAll"
        >
          <img
            class="action-control-icon"
            :src="isPaused ? playIcon : pauseIcon"
            :alt="isPaused ? 'Возобновить' : 'Пауза'"
          />
          {{ isPaused ? 'Возобновить загрузку' : 'Приостановить загрузку' }}
        </button>

        <button
          v-else
          type="button"
          class="action-control-btn"
          @click="clearCompleted"
        >
          <img
            class="action-control-icon"
            :src="basketIcon"
            alt="Очистить"
          />
          Очистить список
        </button>
      </div>

      <!-- Завершённые загрузки -->
      <section v-if="completedDownloads.length > 0" class="downloads-section">
        <h3 class="section-label">Завершено ({{ completedDownloads.length }})</h3>

        <div class="downloads-list">
          <DownloadCard
            v-for="item in completedDownloads"
            :key="item.id"
            :title="item.title"
            :date="item.date"
            :subtitle="item.subtitle"
            :size-label="item.sizeLabel"
            :progress="item.progress"
            :status="item.status"
            @remove="removeDownload(item.id)"
          />
        </div>
      </section>

      <!-- Активная загрузка -->
      <section v-if="activeDownload" class="downloads-section">
        <h3 class="section-label">В процессе</h3>

        <div class="downloads-list">
          <DownloadCard
            :title="activeDownload.title"
            :date="activeDownload.date"
            :subtitle="activeDownload.subtitle"
            :size-label="activeDownload.sizeLabel"
            :progress="activeDownload.progress"
            :status="activeDownload.status"
            @remove="removeDownload(activeDownload.id)"
          />
        </div>
      </section>

      <!-- Очередь загрузок -->
      <section v-if="queuedDownloads.length > 0" class="downloads-section">
        <h3 class="section-label">Очередь ({{ queuedDownloads.length }})</h3>

        <div class="downloads-list">
          <DownloadCard
            v-for="item in queuedDownloads"
            :key="item.id"
            :title="item.title"
            :date="item.date"
            :subtitle="item.subtitle"
            :size-label="item.sizeLabel"
            :progress="item.progress"
            :status="item.status"
            @remove="removeDownload(item.id)"
          />
        </div>
      </section>
    </template>
  </div>
</template>

<style scoped>
.downloads-view {
  display: flex;
  flex-direction: column;
  flex: 1;
  padding: 16px 24px;
  overflow-y: auto;
  box-sizing: border-box;
  gap: 24px;
}

.downloads-section {
  display: flex;
  flex-direction: column;
  gap: 12px;
  padding-top: 16px;
}

.section-header {
  display: flex;
  align-items: center;
}

/* Кнопка управления загрузками (Приостановить / Возобновить / Очистить) */
.action-control-btn {
  display: inline-flex;
  align-items: center;
  gap: 8px;
  background: transparent;
  border: none;
  padding: 0;
  color: var(--color-text-default);
  font-size: var(--font-size-body-medium);
  line-height: var(--line-height-body-medium);
  font-family: inherit;
  cursor: pointer;
  transition: opacity 0.15s ease;
}

.action-control-btn:hover {
  opacity: 0.85;
}

.action-control-icon {
  width: 24px;
  height: 24px;
  object-fit: contain;
}

.section-label {
  color: var(--color-text-default);
}

.downloads-list {
  display: flex;
  flex-direction: column;
  gap: 12px;
}
</style>
