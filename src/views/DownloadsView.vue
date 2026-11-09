<script setup lang="ts">
import DownloadCard from '@/components/ui/DownloadCard.vue'

// Пример списка активных загрузок
const downloads = [
  { id: 1, title: 'Proton CachyOS latest', meta: '27.10.2026 | 1.7 GB', progress: 88 },
  { id: 2, title: 'Proton CachyOS latest', meta: '27.10.2026 | 1.7 GB', progress: 0 },
  { id: 3, title: 'Proton CachyOS latest', meta: '27.10.2026 | 1.7 GB', progress: 0 },
  { id: 3, title: 'Proton CachyOS latest', meta: '27.10.2026 | 1.7 GB', progress: 0 },
]

</script>

<template>
  <div class="downloads-view">
    <h1>Загрузки</h1>
    <div class="downloads-list">
      <DownloadCard
          v-for="item in downloads"
          :key="item.id"
          :title="item.title"
          :meta="item.meta"
          :progress="item.progress"
      />
    </div>
  </div>
</template>

<style scoped>
.downloads-view {
  padding: 24px;
  width: 100%;
  box-sizing: border-box;
}

.downloads-list {
  padding: 16px 0;
  display: flex;
  flex-direction: column;
  gap: 16px; /* Отступ между карточками загрузок */
  max-width: 1600px;
}
</style>