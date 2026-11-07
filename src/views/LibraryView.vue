<script setup lang="ts">
import { ref, computed } from 'vue'

interface Game {
  id: string
  title: string
  cover: string
  isFavorite: boolean
  isInstalled: boolean
}

// Активная вкладка (все, избранное, установлено)
const activeTab = ref<'all' | 'favorites' | 'installed'>('all')
const searchQuery = ref('')

// Тестовые данные (игры со скриншотов)
const games = ref<Game[]>([
  { id: '1', title: 'Astral Nomad', cover: 'https://picsum.photos/seed/astral/300/450', isFavorite: true, isInstalled: true },
  { id: '2', title: 'Ember Crown', cover: 'https://picsum.photos/seed/ember/300/450', isFavorite: true, isInstalled: true },
  { id: '3', title: 'Neon Apex', cover: 'https://picsum.photos/seed/neon/300/450', isFavorite: false, isInstalled: true },
  { id: '4', title: 'Greenhaven', cover: 'https://picsum.photos/seed/green/300/450', isFavorite: true, isInstalled: false },
  { id: '5', title: 'Below Zero Signal', cover: 'https://picsum.photos/seed/zero/300/450', isFavorite: false, isInstalled: true },
  { id: '6', title: 'Iron Chorus', cover: 'https://picsum.photos/seed/iron/300/450', isFavorite: true, isInstalled: false },
  { id: '7', title: 'Tides of Aether', cover: 'https://picsum.photos/seed/tides/300/450', isFavorite: false, isInstalled: false },
  { id: '8', title: 'Moonlit Ronin', cover: 'https://picsum.photos/seed/moon/300/450', isFavorite: true, isInstalled: true },
  { id: '9', title: 'Circuit Wraith', cover: 'https://picsum.photos/seed/circuit/300/450', isFavorite: false, isInstalled: true },
  { id: '10', title: 'Wildwood Pact', cover: 'https://picsum.photos/seed/wild/300/450', isFavorite: true, isInstalled: false },
  { id: '11', title: 'Red Horizon', cover: 'https://picsum.photos/seed/red/300/450', isFavorite: false, isInstalled: false },
  { id: '12', title: 'Clockwork Isles', cover: 'https://picsum.photos/seed/clock/300/450', isFavorite: false, isInstalled: true }
])

// Подсчет количества по категориям
const totalCount = computed(() => games.value.length)
const favoritesCount = computed(() => games.value.filter(g => g.isFavorite).length)
const installedCount = computed(() => games.value.filter(g => g.isInstalled).length)

// Фильтрация списка игр
const filteredGames = computed(() => {
  return games.value.filter(game => {
    const matchesTab =
        activeTab.value === 'all' ||
        (activeTab.value === 'favorites' && game.isFavorite) ||
        (activeTab.value === 'installed' && game.isInstalled)

    const matchesSearch = game.title.toLowerCase().includes(searchQuery.value.toLowerCase())

    return matchesTab && matchesSearch
  })
})
</script>

<template>
  <div class="library-view">
    <!-- Шапка библиотеки: Табы, Поиск и Кнопки управления -->
    <div class="library-header">
      <div class="tabs">
        <button
            class="tab-btn"
            :class="{ active: activeTab === 'all' }"
            @click="activeTab = 'all'"
        >
          Все <span class="count">({{ totalCount }})</span>
        </button>
        <button
            class="tab-btn"
            :class="{ active: activeTab === 'favorites' }"
            @click="activeTab = 'favorites'"
        >
          Избранное <span class="count">({{ favoritesCount }})</span>
        </button>
        <button
            class="tab-btn"
            :class="{ active: activeTab === 'installed' }"
            @click="activeTab = 'installed'"
        >
          Установлено <span class="count">({{ installedCount }})</span>
        </button>
      </div>

      <div class="library-actions">
        <!-- Поиск -->
        <div class="search-box">
          <svg class="search-icon" viewBox="0 0 20 20" fill="none">
            <path d="M9 17A8 8 0 1 0 9 1a8 8 0 0 0 0 16zM19 19l-4.35-4.35" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round"/>
          </svg>
          <input
              v-model="searchQuery"
              type="text"
              placeholder="Название игры, разработчик, издатель"
              class="search-input"
          />
        </div>

        <!-- Кнопки фильтров / сортировки -->
        <button class="action-btn">
          <svg class="btn-icon" viewBox="0 0 16 16" fill="none">
            <path d="M2 4h12M4 8h8M6 12h4" stroke="currentColor" stroke-width="1.5" stroke-linecap="round"/>
          </svg>
          Фильтры
        </button>

        <button class="action-btn">
          <svg class="btn-icon" viewBox="0 0 16 16" fill="none">
            <path d="M3 5h10M3 8h7M3 11h4" stroke="currentColor" stroke-width="1.5" stroke-linecap="round"/>
          </svg>
          Сортировка
        </button>

        <button class="action-btn">
          <svg class="btn-icon" viewBox="0 0 16 16" fill="none">
            <circle cx="8" cy="8" r="6" stroke="currentColor" stroke-width="1.5"/>
          </svg>
          Персонализация
        </button>
      </div>
    </div>

    <!-- Сетка карточек игр -->
    <div class="games-grid-container">
      <div v-if="filteredGames.length > 0" class="games-grid">
        <div v-for="game in filteredGames" :key="game.id" class="game-card">
          <div class="card-image-wrapper">
            <img :src="game.cover" :alt="game.title" class="game-cover" />
          </div>
          <div class="game-info">
            <span class="game-title">{{ game.title }}</span>
          </div>
        </div>
      </div>

      <div v-else class="empty-state">
        Игры не найдены
      </div>
    </div>
  </div>
</template>

<style scoped>
.library-view {
  display: flex;
  flex-direction: column;
  height: 100%;
  padding: 24px 32px;
  gap: 24px;
  overflow: hidden;
  background-color: var(--color-surface-default);
}

/* Шапка */
.library-header {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 16px;
  flex-shrink: 0;
  flex-wrap: wrap;
}

/* Табы */
.tabs {
  display: flex;
  gap: 8px;
}

.tab-btn {
  background: transparent;
  border: none;
  font-family: inherit;
  font-size: 13px;
  font-weight: 500;
  color: var(--color-text-secondary);
  cursor: pointer;
  padding: 6px 12px;
  border-radius: var(--radius-default);
  transition: all 0.15s ease;
}

.tab-btn:hover {
  color: var(--color-text-default);
  background-color: var(--color-surface-soft);
}

.tab-btn.active {
  color: var(--color-text-default);
  background-color: var(--color-surface-soft);
  font-weight: 600;
}

.count {
  opacity: 0.6;
}

/* Действия (поиск и фильтры) */
.library-actions {
  display: flex;
  align-items: center;
  gap: 12px;
}

.search-box {
  position: relative;
  width: 280px;
}

.search-icon {
  position: absolute;
  left: 10px;
  top: 50%;
  transform: translateY(-50%);
  width: 14px;
  height: 14px;
  color: var(--color-text-secondary);
  pointer-events: none;
}

.search-input {
  width: 100%;
  height: 34px;
  padding: 0 12px 0 32px;
  background-color: var(--color-surface-soft);
  border: 1px solid var(--color-border-secondary);
  border-radius: var(--radius-default);
  color: var(--color-text-default);
  font-family: inherit;
  font-size: 12px;
  outline: none;
  transition: border-color 0.15s ease, background-color 0.15s ease;
}

.search-input:focus {
  border-color: var(--color-border-primary);
  background-color: var(--color-surface-strong);
}

.action-btn {
  display: inline-flex;
  align-items: center;
  gap: 6px;
  height: 34px;
  padding: 0 12px;
  background-color: transparent;
  border: 1px solid var(--color-border-secondary);
  border-radius: var(--radius-default);
  color: var(--color-text-secondary);
  font-family: inherit;
  font-size: 12px;
  font-weight: 500;
  cursor: pointer;
  transition: all 0.15s ease;
}

.action-btn:hover {
  background-color: var(--color-surface-soft);
  color: var(--color-text-default);
  border-color: var(--color-border-primary);
}

.btn-icon {
  width: 24px;
  height: 24px;
}

/* Сетка карточек */
.games-grid-container {
  flex: 1;
  overflow-y: auto;
  padding-bottom: 24px;
}

.games-grid {
  display: grid;
  grid-template-columns: repeat(auto-fill, minmax(160px, 1fr));
  gap: 20px;
}

/* Карточка игры */
.game-card {
  display: flex;
  flex-direction: column;
  background-color: var(--color-surface-soft);
  border: 1px solid var(--color-border-secondary);
  border-radius: var(--radius-default);
  overflow: hidden;
  cursor: pointer;
  transition: transform 0.2s ease, border-color 0.2s ease, box-shadow 0.2s ease;
}

.game-card:hover {
  transform: translateY(-4px);
  border-color: var(--color-border-primary);
  box-shadow: 0 8px 20px rgba(0, 0, 0, 0.4);
}

.card-image-wrapper {
  width: 100%;
  aspect-ratio: 2 / 3;
  overflow: hidden;
  background-color: rgba(0, 0, 0, 0.2);
}

.game-cover {
  width: 100%;
  height: 100%;
  object-fit: cover;
  transition: transform 0.3s ease;
}

.game-card:hover .game-cover {
  transform: scale(1.03);
}

.game-info {
  padding: 10px 12px;
}

.game-title {
  font-size: 12px;
  font-weight: 600;
  color: var(--color-text-default);
  white-space: nowrap;
  overflow: hidden;
  text-overflow: ellipsis;
  display: block;
}

.empty-state {
  display: flex;
  align-items: center;
  justify-content: center;
  height: 200px;
  color: var(--color-text-secondary);
  font-size: 14px;
}
</style>