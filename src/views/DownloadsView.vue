<script setup lang="ts">
import { ref } from 'vue'
import DownloadCard from '@/components/ui/DownloadCard.vue'

// Мок-данные для активной загрузки и очереди
const activeDownload = ref({
  id: 1,
  title: 'Proton CachyOS latest',
  meta: '27.10.2026 | 1.7 GB',
  progress: 88
})

const queuedDownloads = ref([
  { id: 2, title: 'Proton CachyOS latest', meta: '27.10.2026 | 1.7 GB', progress: 0 },
  { id: 3, title: 'Proton CachyOS latest', meta: '27.10.2026 | 1.7 GB', progress: 0 },
  { id: 4, title: 'Proton CachyOS latest', meta: '27.10.2026 | 1.7 GB', progress: 0 }
])

const togglePause = () => {
  // Логика паузы/возобновления загрузки
  console.log('Pause/Resume clicked')
}
</script>

<template>
  <div class="downloads-view">
    <!-- Заголовок страницы -->
    <h1 class="page-title">Загрузки</h1>

    <!-- Активная загрузка -->
    <div class="downloads-section">
      <div class="section-header">
        <button class="action-control-btn" @click="togglePause">
          <svg width="16" height="16" viewBox="0 0 16 16" fill="none" xmlns="http://www.w3.org/2000/svg">
            <path d="M5.333 4v8M10.667 4v8" stroke="currentColor" stroke-width="1.5" stroke-linecap="round"/>
          </svg>
          Приостановить загрузку
        </button>
      </div>

      <div class="section-label">В процессе</div>

      <div class="downloads-list">
        <DownloadCard
            :title="activeDownload.title"
            :meta="activeDownload.meta"
            :progress="activeDownload.progress"
        />
      </div>
    </div>

    <!-- Очередь загрузок -->
    <div class="downloads-section">
      <div class="section-label">Очередь ({{ queuedDownloads.length }})</div>

      <div class="downloads-list">
        <DownloadCard
            v-for="item in queuedDownloads"
            :key="item.id"
            :title="item.title"
            :meta="item.meta"
            :progress="item.progress"
        />
      </div>
    </div>
  </div>
</template>

<style scoped>
.downloads-view {
  display: flex;
  flex-direction: column;
  flex: 1;
  padding: 24px 32px;
  overflow-y: auto;
  box-sizing: border-box;
  gap: 24px;
}

.page-title {
  font-size: 24px;
  font-weight: 600;
  color: var(--color-text-default);
  margin: 0;
}

.downloads-section {
  display: flex;
  flex-direction: column;
  gap: 12px;
}

.section-header {
  display: flex;
  align-items: center;
}

/* Кнопка управления загрузкой (Приостановить) */
.action-control-btn {
  display: inline-flex;
  align-items: center;
  gap: 8px;
  background: transparent;
  border: none;
  padding: 0;
  color: var(--color-text-secondary);
  font-size: 14px;
  font-family: inherit;
  cursor: pointer;
  transition: color 0.15s ease;
}

.action-control-btn:hover {
  color: var(--color-text-default);
}

.section-label {
  font-size: 14px;
  font-weight: 500;
  color: var(--color-text-secondary);
}

.downloads-list {
  display: flex;
  flex-direction: column;
  gap: 12px;
  max-width: 1556px; /* Соответствует ширине из макета */
}
</style>