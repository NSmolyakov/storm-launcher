<script setup lang="ts">
import { ref, computed, onMounted, watchEffect } from 'vue'
import { useRouter } from 'vue-router'
import { useGames } from '../composables/useGames'
import BaseSearchField from '@/components/ui/BaseSearchField.vue'
import BaseSegments from '@/components/ui/BaseSegments.vue'
import GameCard from '@/components/ui/GameCard.vue'
import LibraryControls from '@/components/shell/LibraryControls.vue'
import BaseDropZone from '@/components/ui/BaseDropZone.vue'
import BaseButton from '@/components/ui/BaseButton.vue'
import LibraryFiltersDrawer from '@/components/overlays/LibraryFiltersDrawer.vue'
import { useLibraryFilters } from '@/composables/library'
import type { DropdownOption } from '@/types/dropdown'
import LibraryPersonalizationDrawer from '@/components/overlays/LibraryPersonalizationDrawer.vue'

const router = useRouter()
const { games, gamesCount, favoritesCount, fetchGames } = useGames()
const { filterSettings } = useLibraryFilters()

const searchQuery = ref('')
const activeTab = ref('all')

const sortBy = ref('name')

const sortOptions: DropdownOption[] = [
  { label: 'По названию', value: 'name' },
  { label: 'Недавно запущенные', value: 'recent', meta: 'Proton' },
  { label: 'Размер', value: 'size' },
]

const tabs = ref([
  { value: 'all', label: 'Все', badge: 0 },
  { value: 'favorites', label: 'Избранное', badge: 0 },
])

// Синхронизируем счётчики вкладок с общим состоянием библиотеки
watchEffect(() => {
  if (tabs.value[0]) {
    tabs.value[0].badge = gamesCount.value
  }
  if (tabs.value[1]) {
    tabs.value[1].badge = favoritesCount.value
  }
})

function matchesSource(rawSource?: string | null): boolean {
  const normalized = (rawSource ?? '').toLowerCase()
  const { sources } = filterSettings.value

  if (normalized.includes('steam')) return sources.steam
  if (normalized.includes('epic')) return sources.epic
  if (normalized.includes('heroic')) return sources.heroic
  return sources.local
}

const filteredGames = computed(() => {
  const query = searchQuery.value.trim().toLowerCase()

  const filtered = games.value.filter((game) => {
    if (activeTab.value === 'favorites' && !game.isFavorite) {
      return false
    }
    if (!matchesSource(game.source)) {
      return false
    }
    if (query && !game.title.toLowerCase().includes(query)) {
      return false
    }
    return true
  })

  return [...filtered].sort((a, b) => {
    if (filterSettings.value.sortBy === 'title') {
      return a.title.localeCompare(b.title)
    }
    if (filterSettings.value.sortBy === 'added') {
      return (b.lastPlayed ?? 0) - (a.lastPlayed ?? 0)
    }
    // По времени в игре — временный фолбэк по алфавиту
    return a.title.localeCompare(b.title)
  })
})

const shouldSeparateFavorites = computed(() => {
  return (
      activeTab.value === 'all' &&
      filterSettings.value.grouping === 'separate-favorites' &&
      filteredGames.value.some((game) => Boolean(game.isFavorite))
  )
})

const favoriteGames = computed(() =>
    filteredGames.value.filter((game) => Boolean(game.isFavorite))
)

const otherGames = computed(() =>
    filteredGames.value.filter((game) => !game.isFavorite)
)

const handleGameClick = (id: string) => {
  router.push({
    name: 'game-detail',
    params: { id },
  })
}

const handleFileDrop = (files: FileList) => {
  console.log('Файл перетащен:', files[0]?.name)
}

const openAddGameModal = () => {
  console.log('Открыть модалку добавления игры')
}

onMounted(() => {
  fetchGames()
})
</script>

<template>
  <Teleport to="#headbar-content-outlet">
    <div class="library-headbar-controls">
      <BaseSearchField
          v-model="searchQuery"
          class="flex-search"
          placeholder="Название игры, разработчик, издатель"
      />
      <BaseSegments v-model="activeTab" :items="tabs" />
      <LibraryControls
          v-model:sort-by="sortBy"
          :sort-options="sortOptions"
      />
    </div>
  </Teleport>

  <div class="library-view">
    <template v-if="filteredGames.length > 0">
      <template v-if="shouldSeparateFavorites">
        <section v-if="favoriteGames.length > 0" class="library-group">
          <h3 class="library-group-title">
            Избранное ({{ favoriteGames.length }})
          </h3>
          <div class="games-grid">
            <GameCard
                v-for="game in favoriteGames"
                :key="game.id"
                :title="game.title"
                :cover="game.cover"
                :source="game.source"
                @click="handleGameClick(game.id)"
            />
          </div>
        </section>

        <section v-if="otherGames.length > 0" class="library-group">
          <h3 class="library-group-title">
            Без категории ({{ otherGames.length }})
          </h3>
          <div class="games-grid">
            <GameCard
                v-for="game in otherGames"
                :key="game.id"
                :title="game.title"
                :cover="game.cover"
                :source="game.source"
                @click="handleGameClick(game.id)"
            />
          </div>
        </section>
      </template>

      <div v-else class="games-grid">
        <GameCard
            v-for="game in filteredGames"
            :key="game.id"
            :title="game.title"
            :cover="game.cover"
            :source="game.source"
            @click="handleGameClick(game.id)"
        />
      </div>
    </template>

    <BaseDropZone v-if="games.length === 0" @drop-file="handleFileDrop">
      <div class="empty-state-content">
        <div class="empty-icon">💻</div>
        <h2>Библиотека пуста</h2>
        <p class="empty-subtitle text-body-medium">Давай в неё что-нибудь добавим</p>

        <BaseButton
            variant="primary"
            size="lg"
            icon-name="Plus"
            @click="openAddGameModal"
        >
          Добавить игру
        </BaseButton>

        <p class="text-caption">Или просто перенесите файл в эту область</p>
      </div>
    </BaseDropZone>

    <LibraryFiltersDrawer />
    <LibraryPersonalizationDrawer />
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
  scrollbar-width: none;
  gap:32px;
}

.library-group {
  display: flex;
  flex-direction: column;
  gap: 16px;
}

.library-group-title {
  margin: 0;
  font-weight: 500;
  color: var(--color-text-default);
}


.games-grid {
  display: grid;
  grid-template-columns: repeat(auto-fill, minmax(210px, 1fr));
  gap: 16px;
  width: 100%;
}

.empty-state-content {
  display: flex;
  flex-direction: column;
  align-items: center;
  text-align: center;
  color: var(--color-text-default);
  gap: 20px;
}

.empty-icon {
  font-size: 48px;
  margin-bottom: 4px;
}
</style>