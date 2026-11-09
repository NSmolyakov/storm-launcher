<script setup lang="ts">
import { ref, computed } from 'vue'
import BaseSearchField from '@/components/ui/BaseSearchField.vue'
import BaseSegments from '@/components/ui/BaseSegments.vue'

// Состояние поиска и табов
const searchQuery = ref('')
const activeTab = ref('all')

const tabs = [
  { value: 'all', label: 'Все', badge: 4 },
  { value: 'favorites', label: 'Избранное', badge: 2 },
  { value: 'installed', label: 'Установлено', badge: 3 }
]

// Мок-данные для тестирования сетки
interface Game {
  id: number
  title: string
  genre: string
  cover: string
  isFavorite: boolean
  isInstalled: boolean
}

const games = ref<Game[]>([
  { id: 1, title: 'Cyberpunk 2077', genre: 'RPG / Экшен', cover: 'https://images.unsplash.com/photo-1542751371-adc38448a05e?w=500&auto=format&fit=crop&q=60', isFavorite: true, isInstalled: true },
  { id: 2, title: 'Hades II', genre: 'Roguelike / Инди', cover: 'https://images.unsplash.com/photo-1538481199705-c710c4e965fc?w=500&auto=format&fit=crop&q=60', isFavorite: true, isInstalled: true },
  { id: 3, title: 'Baldur’s Gate 3', genre: 'RPG / Стратегия', cover: 'https://images.unsplash.com/photo-1612287233002-91d0f53267c7?w=500&auto=format&fit=crop&q=60', isFavorite: false, isInstalled: true },
  { id: 4, title: 'Eden Ring: Nightreign', genre: 'Экшен / Souls-like', cover: 'https://images.unsplash.com/photo-1511512578047-dfb367046420?w=500&auto=format&fit=crop&q=60', isFavorite: false, isInstalled: false }
])

// Фильтрация игр по поиску и вкладкам
const filteredGames = computed(() => {
  return games.value.filter(game => {
    // Фильтр по табам
    if (activeTab.value === 'favorites' && !game.isFavorite) return false
    if (activeTab.value === 'installed' && !game.isInstalled) return false

    // Фильтр по строке поиска
    if (searchQuery.value.trim()) {
      return game.title.toLowerCase().includes(searchQuery.value.toLowerCase())
    }

    return true
  })
})
</script>

<template>
  <!-- Телепортируем контролы в шапку -->
  <Teleport to="#headbar-content-outlet">
    <div class="library-headbar-controls">
      <BaseSearchField
          v-model="searchQuery"
          class="flex-search"
          placeholder="Поиск по библиотеке..."
      />
      <BaseSegments
          v-model="activeTab"
          :items="tabs"
      />
      <div class="action-buttons-group">
        <button class="action-btn">
          <img src="@/assets/icons/stylized/Filters-Stylized.svg" alt="Фильтры"/>
          Фильтры
        </button>
        <button class="action-btn">
          <img src="@/assets/icons/stylized/Sort-Stylized.svg" alt="Сортировка"/>
          Сортировка
        </button>
        <button class="action-btn">
          <img src="@/assets/icons/stylized/Edit-Stylized.svg" alt="Персонализация"/>
          Персонализация
        </button>
      </div>
    </div>
  </Teleport>

  <!-- Контент страницы -->
  <div class="library-view">
    <div v-if="filteredGames.length > 0" class="games-grid">
      <div v-for="game in filteredGames" :key="game.id" class="game-card">
        <div class="game-cover-wrapper">
          <img :src="game.cover" :alt="game.title" class="game-cover" />
          <div class="game-overlay">
            <button class="play-btn">Запустить</button>
          </div>
        </div>
        <div class="game-info">
          <h3 class="game-title">{{ game.title }}</h3>
          <span class="game-genre">{{ game.genre }}</span>
        </div>
      </div>
    </div>

    <!-- Заглушка, если ничего не найдено -->
    <div v-else class="empty-state">
      <p>Игры не найдены</p>
    </div>
  </div>
</template>

<style scoped>
.library-headbar-controls {
  display: flex;
  align-items: center;
  gap: 16px;
  width: 100%;
}

.flex-search {
  flex: 1;
  min-width: 200px;
}

.library-view {
  display: flex;
  flex-direction: column;
  flex: 1;
  padding: 24px;
  overflow-y: auto;
  box-sizing: border-box;
}

/* Адаптивная сетка карточек */
.games-grid {
  display: grid;
  grid-template-columns: repeat(auto-fill, minmax(240px, 1fr));
  gap: 20px;
  width: 100%;
}

.game-card {
  display: flex;
  flex-direction: column;
  background-color: var(--color-surface-medium, rgba(255, 255, 255, 0.04));
  border-radius: var(--radius-default, 8px);
  overflow: hidden;
  transition: transform 0.2s ease, background-color 0.2s ease;
  cursor: pointer;
}

.game-card:hover {
  transform: translateY(-4px);
  background-color: var(--color-surface-soft, rgba(255, 255, 255, 0.08));
}

.game-cover-wrapper {
  position: relative;
  width: 100%;
  aspect-ratio: 16 / 9;
  overflow: hidden;
}

.game-cover {
  width: 100%;
  height: 100%;
  object-fit: cover;
}

.game-overlay {
  position: absolute;
  inset: 0;
  background: rgba(0, 0, 0, 0.4);
  display: flex;
  align-items: center;
  justify-content: center;
  opacity: 0;
  transition: opacity 0.2s ease;
}

.game-card:hover .game-overlay {
  opacity: 1;
}

.play-btn {
  padding: 8px 16px;
  background-color: var(--color-surface-accent, #3b82f6);
  color: #fff;
  border: none;
  border-radius: 6px;
  font-weight: 500;
  cursor: pointer;
  transition: transform 0.1s ease;
}

.play-btn:active {
  transform: scale(0.95);
}

.game-info {
  padding: 12px 16px;
  display: flex;
  flex-direction: column;
  gap: 4px;
}

.game-title {
  font-size: 15px;
  font-weight: 500;
  color: var(--color-text-default);
  margin: 0;
  white-space: nowrap;
  overflow: hidden;
  text-overflow: ellipsis;
}

.game-genre {
  font-size: 12px;
  color: var(--color-text-secondary);
}

.empty-state {
  display: flex;
  align-items: center;
  justify-content: center;
  height: 200px;
  color: var(--color-text-secondary);
  font-size: 14px;
}
.action-buttons-group {
  display: flex;
  align-items: center;
  background-color: var(--color-surface-soft);
  height: 48px;
  border-radius: var(--radius-default);
}

.action-btn {
  display: flex;
  align-items: center;
  gap: 6px;
  background: transparent;
  color: var(--color-text-default);
  padding: 0 12px;
  height: 100%;
  font-size: var(--font-size-body-medium);
  cursor: pointer;
  transition: all 0.15s ease;
  border: none;
}

.action-btn:hover {
  background-color: var(--color-surface-soft);
  color: var(--color-text-default);
}
</style>