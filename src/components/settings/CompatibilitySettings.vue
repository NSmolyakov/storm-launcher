<script setup lang="ts">
import { ref } from 'vue'
import BaseSearchField from '@/components/ui/BaseSearchField.vue'
import BaseSegments from '@/components/ui/BaseSegments.vue'

const activeTypeTab = ref('all')
const typeTabs = [
  { value: 'all', label: 'Все' },
  { value: 'cachyos', label: 'Proton CachyOS' },
  { value: 'ge', label: 'Proton-GE' },
]

const activeStatusTab = ref('all')
const statusTabs = [
  { value: 'all', label: 'Все' },
  { value: 'installed', label: 'Установлено' },
]

const searchQuery = ref('')

const getIconUrl = (name: string) => {
  return new URL(`../../assets/icons/stylized/${name}-Stylized.svg`, import.meta.url).href
}

// Моковые данные для списка слоев совместимости (как на макете)
const compatibilityItems = ref([
  { id: 1, name: 'Proton Cachy OS latest', info: '27.10.2026 | 1.7 GB', isDefault: true, installed: true },
  { id: 2, name: 'Proton Cachy OS Version 11.0-20261015', info: '07.09.2026 | 312 MB', isDefault: false, installed: true },
  { id: 3, name: 'GE-Proton 11-12 Released', info: '07.09.2026 | 312 MB', isDefault: false, installed: true },
  { id: 4, name: 'Proton Cachy OS Version 11.0-20261015', info: '07.09.2026 | 312 MB', isDefault: false, installed: false },
  { id: 5, name: 'GE-Proton 11-12 Released', info: '07.09.2026 | 312 MB', isDefault: false, installed: false },
])
</script>

<template>
  <div class="compatibility-section">

    <!-- Верхняя панель фильтров и поиска -->
    <div class="compatibility-header">
      <div class="filters-row">
        <div class="filters-segments">
        <BaseSegments v-model="activeTypeTab" :items="typeTabs" />
        <BaseSegments v-model="activeStatusTab" :items="statusTabs" />
        </div>
        <div class="filters-right">
          <button class="sort-button">
            <img src="@/assets/icons/stylized/Sort-Stylized.svg" alt="Sort" />
            <p>Сортировка</p>
          </button>
        </div>
      </div>

      <!-- Поисковая строка -->
      <BaseSearchField
          v-model="searchQuery"
          placeholder="Название слоя совместимости, версии"
      />
    </div>

    <!-- Список карточек -->
    <div class="compatibility-list">
      <div
          v-for="item in compatibilityItems"
          :key="item.id"
          class="compatibility-card"
      >
        <div class="card-left">
          <!-- Иконка статуса (корзина / скачать) -->
          <button class="action-icon-btn" :title="item.installed ? 'Удалить' : 'Установить'">
            <img
                v-if="item.installed"
                :src="getIconUrl('Basket')"
                alt="Удалить"
            />
            <img
                v-else
                :src="getIconUrl('Download')"
                alt="Установить"
            /></button>


          <div class="card-meta">
            <h3 class="item-title">{{ item.name }}</h3>
            <span class="item-details">{{ item.info }}</span>
          </div>
        </div>

        <div class="card-right">
          <span v-if="item.isDefault" class="default-badge">По умолчанию</span>
        </div>
      </div>
    </div>

  </div>
</template>

<style scoped>
.compatibility-section {
  display: flex;
  flex-direction: column;
  gap: 20px;
  height: 100%;
}

.compatibility-header {
  display: flex;
  flex-direction: column;
  gap: 16px;
}

.filters-row {
  display: flex;
  justify-content: space-between;
}

.filters-segments{
  display: flex;
  gap:16px;
}
.filters-right {
  display: flex;
  align-items: center;
  gap: 12px;
}

.sort-button {
  display: flex;
  align-items: center;
  gap: 8px;
  background: var(--color-surface-soft);
  padding: 8px 12px;
  color: var(--color-text-default, #ffffff);
  font-size: 13px;
  cursor: pointer;
  transition: all 0.2s ease;
  border: none;
  border-radius: var(--radius-default);
}

.sort-button:hover {
  background: rgba(255, 255, 255, 0.08);
  border-color: rgba(255, 255, 255, 0.15);
}

.compatibility-list {
  display: flex;
  flex-direction: column;
  gap: 16px;
  overflow-y: auto;
  padding-right: 4px;
}

.compatibility-card {
  display: flex;
  align-items: center;
  justify-content: space-between;
  padding: 14px 16px;
  background: var(--color-surface-soft);
  border-radius: var(--radius-default);
  transition: all 0.2s ease;
}

.compatibility-card:hover {
  background: var(--color-surface-medium);
}

.card-left {
  display: flex;
  align-items: center;
  gap: 14px;
}

.action-icon-btn {
  background: transparent;
  border: none;
  color: var(--color-text-secondary, rgba(255, 255, 255, 0.6));
  cursor: pointer;
  padding: 4px;
  display: flex;
  align-items: center;
  justify-content: center;
  transition: color 0.2s ease;
}

.action-icon-btn:hover {
  color: var(--color-text-default, #ffffff);
}

.card-meta {
  display: flex;
  flex-direction: column;
  gap: 10px;
}

.item-title {
  color: var(--color-text-default, #ffffff);
}

.item-details {
  font-size: var(--font-size-body-small);
  color: var(--color-text-secondary, rgba(255, 255, 255, 0.5));
}

.default-badge {
  padding: 4px 10px;
  background: var(--color-surface-accent);
  color: var(--color-text-inverse);
  border: var(--color-border-primary);
}
</style>