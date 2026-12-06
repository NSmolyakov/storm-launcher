<script setup lang="ts">
import DownloadCard from '@/components/ui/DownloadCard.vue'
import { useDownloads } from '@/composables/useDownloads'
import pauseIcon from '@/assets/icons/stylized/Pause-Stylized.svg'
import playIcon from '@/assets/icons/stylized/Play-Stylized.svg'

const {
  activeDownload,
  queuedDownloads,
  totalPendingCount,
  isPaused,
  togglePauseAll,
} = useDownloads()
</script>

<template>
  <div class="downloads-view">
    <div v-if="totalPendingCount === 0" class="downloads-empty">
      <img
        class="downloads-empty-icon"
        src="@/assets/icons/stylized/Download-Stylized.svg"
        alt=""
      />
      <p class="downloads-empty-text">Нет активных загрузок</p>
    </div>

    <template v-else>
      <!-- Заголовок страницы -->
      <h1>Загрузки</h1>
      <div class="section-header">
        <button type="button" class="action-control-btn" @click="togglePauseAll">
          <img
            class="action-control-icon"
            :src="isPaused ? playIcon : pauseIcon"
            :alt="isPaused ? 'Возобновить' : 'Пауза'"
          />
          {{ isPaused ? 'Возобновить загрузку' : 'Приостановить загрузку' }}
        </button>
      </div>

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

.downloads-empty {
  flex: 1;
  display: flex;
  flex-direction: column;
  align-items: center;
  justify-content: center;
  gap: 16px;
  text-align: center;
  user-select: none;
}

.downloads-empty-icon {
  width: 72px;
  height: 72px;
  object-fit: contain;
}

.downloads-empty-text {
  font-size: var(--font-size-body-large);
  line-height: var(--line-height-body-large);
  color: var(--color-text-default);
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

/* Кнопка управления загрузкой (Приостановить / Возобновить) */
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
