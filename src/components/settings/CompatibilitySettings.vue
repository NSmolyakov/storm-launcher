<script setup lang="ts">
import { ref, onMounted } from 'vue'
import { invoke } from '@tauri-apps/api/core'

import BaseSearchField from '@/components/ui/BaseSearchField.vue'
import BaseSegments from '@/components/ui/BaseSegments.vue'

interface CompatibilityLayer {
  id: string
  name: string
  info: string
  is_default: boolean
  installed: boolean
}

const activeTypeTab = ref('all')
const typeTabs = [
  { value: 'all', label: 'Все' },
  { value: 'steam', label: 'Steam' },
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
// 3. Делаем массив изначально пустым — он заполнится из бэкенда
const compatibilityItems = ref<CompatibilityLayer[]>([])

// 4. Функция загрузки данных из Rust
const fetchLayers = async () => {
  try {
    const result = await invoke<CompatibilityLayer[]>('get_compatibility_layers')
    compatibilityItems.value = result
  } catch (error) {
    console.error('Ошибка при загрузке слоев совместимости:', error)
  }
}

// 5. Вызываем загрузку при монтировании компонента
onMounted(() => {
  fetchLayers()
})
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
          <span v-if="item.is_default" class="default-badge">По умолчанию</span>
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