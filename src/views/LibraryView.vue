<script setup lang="ts">
import { ref, computed } from 'vue'

interface Game {
  id: string
  title: string
  cover: string
  isFavorite: boolean
  isInstalled: boolean
}

// Текущий активный таб фильтрации
const activeTab = ref<'all' | 'favorites' | 'installed'>('all')
const searchQuery = ref('')

// Временные данные игр (как на макете)
const games = ref<Game[]>([
  { id: '1', title: 'ASTRAL NOMAD', cover: 'https://picsum.photos/seed/astral/400/600', isFavorite: true, isInstalled: true },
  { id: '2', title: 'EMBER CROWN', cover: 'https://picsum.photos/seed/ember/400/600', isFavorite: false, isInstalled: true },
  { id: '3', title: 'NEON APEX', cover: 'https://picsum.photos/seed/neon/400/600', isFavorite: true, isInstalled: false },
  { id: '4', title: 'Greenhaven', cover: 'https://picsum.photos/seed/green/400/600', isFavorite: false, isInstalled: false },
  { id: '5', title: 'BELOW ZERO SIGNAL', cover: 'https://picsum.photos/seed/zero/400/600', isFavorite: true, isInstalled: true },
  { id: '6', title: 'IRON CHORUS', cover: 'https://picsum.photos/seed/iron/400/600', isFavorite: false, isInstalled: false },
  { id: '7', title: 'TIDES OF AETHER', cover: 'https://picsum.photos/seed/aether/400/600', isFavorite: true, isInstalled: false },
  { id: '8', title: 'MOONLIT RONIN', cover: 'https://picsum.photos/seed/ronin/400/600', isFavorite: true, isInstalled: true },
  { id: '9', title: 'CIRCUIT WRAITH', cover: 'https://picsum.photos/seed/circuit/400/600', isFavorite: false, isInstalled: true },
  { id: '10', title: 'WILDWOOD PACT', cover: 'https://picsum.photos/seed/wild/400/600', isFavorite: false, isInstalled: false },
  { id: '11', title: 'RED HORIZON', cover: 'https://picsum.photos/seed/red/400/600', isFavorite: true, isInstalled: false },
  { id: '12', title: 'CLOCKWORK ISLES', cover: 'https://picsum.photos/seed/clock/400/600', isFavorite: false, isInstalled: true },
  { id: '13', title: 'LAST BROADCAST', cover: 'https://picsum.photos/seed/last/400/600', isFavorite: true, isInstalled: false },
  { id: '14', title: 'ECHOES OF TITAN', cover: 'https://picsum.photos/seed/titan/400/600', isFavorite: true, isInstalled: false },
  { id: '15', title: 'VELVET HEIST', cover: 'https://picsum.photos/seed/velvet/400/600', isFavorite: false, isInstalled: true },
  { id: '16', title: 'STORMBOUND', cover: 'https://picsum.photos/seed/storm/400/600', isFavorite: true, isInstalled: false },
  { id: '17', title: 'PIXEL PALADIN', cover: 'https://picsum.photos/seed/pixel/400/600', isFavorite: false, isInstalled: false },
  { id: '18', title: 'BLACKOUT PROTOCOL', cover: 'https://picsum.photos/seed/blackout/400/600', isFavorite: true, isInstalled: true }
])

// Подсчет количества по категориям
const totalCount = computed(() => games.value.length)
const favoritesCount = computed(() => games.value.filter(g => g.isFavorite).length)
const installedCount = computed(() => games.value.filter(g => g.isInstalled).length)

// Фильтрация списка игр
const filteredGames = computed(() => {
  return games.value.filter(game => {
    const matchesTab =
        activeTab.value === 'all' ? true :
            activeTab.value === 'favorites' ? game.isFavorite :
                activeTab.value === 'installed' ? game.isInstalled : true

    const matchesSearch = game.title.toLowerCase().includes(searchQuery.value.toLowerCase())

    return matchesTab && matchesSearch
  })
})
</script>

<template>
  <div class="library-view">
    <!-- Шапка библиотеки (Фильтры, Поиск, Действия) -->
    <header class="library-toolbar">
      <!-- Слева: Табы фильтрации -->
      <div class="filter-tabs">
        <button
            class="tab-btn"
            :class="{ active: activeTab === 'all' }"
            @click="activeTab = 'all'"
        >
          Все <span class="tab-count">({{ totalCount }})</span>
        </button>

        <button
            class="tab-btn"
            :class="{ active: activeTab === 'favorites' }"
            @click="activeTab = 'favorites'"
        >
          Избранное <span class="tab-count">({{ favoritesCount }})</span>
        </button>

        <button
            class="tab-btn"
            :class="{ active: activeTab === 'installed' }"
            @click="activeTab = 'installed'"
        >
          Установлено <span class="tab-count">({{ installedCount }})</span>
        </button>
      </div>

      <!-- В центре: Поисковая строка -->
      <div class="search-box">
        <svg class="search-icon" width="16" height="16" viewBox="0 0 16 16" fill="none">
          <circle cx="7" cy="7" r="5" stroke="currentColor" stroke-width="1.5"/>
          <path d="M11 11L14.5 14.5" stroke="currentColor" stroke-width="1.5" stroke-linecap="round"/>
        </svg>
        <input
            v-model="searchQuery"
            type="text"
            placeholder="Название игры, разработчик, издатель"
            class="search-input"
        />
      </div>

      <!-- Справа: Быстрые действия -->
      <div class="toolbar-actions">
        <button class="action-btn" title="Фильтры">
          <svg width="14" height="14" viewBox="0 0 16 16" fill="none">
            <path d="M2 4H14M4 8H12M6 12H10" stroke="currentColor" stroke-width="1.5" stroke-linecap="round"/>
          </svg>
          <span>Фильтры</span>
        </button>

        <button class="action-btn" title="Сортировка">
          <svg width="14" height="14" viewBox="0 0 16 16" fill="none">
            <path d="M3 5H13M3 8H10M3 11H7" stroke="currentColor" stroke-width="1.5" stroke-linecap="round"/>
          </svg>
          <span>Сортировка</span>
        </button>

        <button class="action-btn" title="Персонализация">
          <svg width="14" height="14" viewBox="0 0 16 16" fill="none">
            <path d="M12 2L14 4L5 13H3V11L12 2Z" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round"/>
          </svg>
          <span>Персонализация</span>
        </button>
      </div>
    </header>

    <!-- Сетка карточек игр -->
    <main class="games-grid-container">
      <div v-if="filteredGames.length > 0" class="games-grid">
        <div
            v-for="game in filteredGames"
            :key="game.id"
            class="game-card"
        >
          <img :src="game.cover" :alt="game.title" class="card-cover" loading="lazy" />
          <div class="card-overlay">
            <h3 class="game-title">{{ game.title }}</h3>
          </div>
        </div>
      </div>

      <!-- Сообщение, если ничего не найдено -->
      <div v-else class="empty-state">
        <p>Игры не найдены</p>
      </div>
    </main>
  </div>
</template>

<style scoped>
.library-view {
  display: flex;
  flex-direction: column;
  height: 100%;
  padding: 16px 24px;
  gap: 20px;
}

/* --- Панель инструментов --- */
.library-toolbar {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 16px;
  flex-wrap: wrap;
}

/* Табы слева */
.filter-tabs {
  display: flex;
  align-items: center;
  gap: 16px;
}

.tab-btn {
  background: transparent;
  border: none;
  color: var(--color-text-secondary);
  font-family: inherit;
  font-size: 13px;
  font-weight: 500;
  cursor: pointer;
  padding: 4px 0;
  transition: color 0.15s ease;
}

.tab-btn:hover {
  color: var(--color-text-default);
}

.tab-btn.active {
  color: var(--color-text-default);
  font-weight: 600;
}

.tab-count {
  color: var(--color-text-secondary);
  font-weight: 400;
  font-size: 12px;
}

/* Поиск по центру */
.search-box {
  position: relative;
  flex: 1;
  max-width: 380px;
  display: flex;
  align-items: center;
}

.search-icon {
  position: absolute;
  left: 12px;
  color: var(--color-text-secondary);
  pointer-events: none;
}

.search-input {
  width: 100%;
  height: 34px;
  padding: 0 12px 0 36px;
  background-color: var(--color-frame-soft);
  border: 1px solid rgba(255, 255, 255, 0.08);
  border-radius: 6px;
  color: var(--color-text-default);
  font-family: inherit;
  font-size: 12px;
  outline: none;
  transition: border-color 0.15s ease, background-color 0.15s ease;
}

.search-input::placeholder {
  color: var(--color-text-secondary);
  opacity: 0.7;
}

.search-input:focus {
  border-color: var(--color-stroke-primary);
  background-color: rgba(0, 0, 0, 0.4);
}

/* Кнопки действий справа */
.toolbar-actions {
  display: flex;
  align-items: center;
  gap: 12px;
}

.action-btn {
  display: flex;
  align-items: center;
  gap: 6px;
  background: transparent;
  border: none;
  color: var(--color-text-secondary);
  font-family: inherit;
  font-size: 12px;
  cursor: pointer;
  padding: 6px 8px;
  border-radius: 6px;
  transition: color 0.15s ease, background-color 0.15s ease;
}

.action-btn:hover {
  color: var(--color-text-default);
  background-color: var(--color-shape-default);
}

/* --- Сетка карточек игр --- */
.games-grid-container {
  flex: 1;
  overflow-y: auto;
  padding-right: 4px;
}

.games-grid {
  display: grid;
  grid-template-columns: repeat(auto-fill, minmax(170px, 1fr));
  gap: 16px;
}

.game-card {
  position: relative;
  aspect-ratio: 2 / 3;
  border-radius: 8px;
  overflow: hidden;
  cursor: pointer;
  background-color: var(--color-frame-default);
  border: 1px solid rgba(255, 255, 255, 0.05);
  transition: transform 0.2s ease, box-shadow 0.2s ease, border-color 0.2s ease;
}

.game-card:hover {
  transform: translateY(-4px);
  border-color: var(--color-stroke-primary);
  box-shadow: 0 8px 24px rgba(0, 0, 0, 0.5);
}

.card-cover {
  width: 100%;
  height: 100%;
  object-fit: cover;
  display: block;
}

.card-overlay {
  position: absolute;
  inset: 0;
  background: linear-gradient(
      to top,
      rgba(13, 15, 18, 0.95) 0%,
      rgba(13, 15, 18, 0.4) 40%,
      transparent 100%
  );
  display: flex;
  align-items: flex-end;
  padding: 12px;
}

.game-title {
  color: var(--color-text-default);
  font-size: 13px;
  font-weight: 700;
  letter-spacing: 0.5px;
  line-height: 1.2;
  text-transform: uppercase;
  text-shadow: 0 2px 4px rgba(0, 0, 0, 0.8);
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