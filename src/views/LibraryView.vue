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
import type { DropdownOption } from '@/types/dropdown.ts'
import BaseDrawer from '@/components/ui/BaseDrawer.vue'

const router = useRouter()
const { games, gamesCount, fetchGames } = useGames()

const searchQuery = ref('')
const activeTab = ref('all')

const sortBy = ref('name')

const sortOptions: DropdownOption[] = [
  { label: 'По названию', value: 'name' },
  { label: 'Недавно запущенные', value: 'recent', meta: 'Proton' },
  { label: 'Размер', value: 'size' },
]

const tabs = [
  { value: 'all', label: 'Все', badge: 0 },
  { value: 'favorites', label: 'Избранное', badge: 0 },
]

// Синхронизируем счётчик первой вкладки с общим состоянием библиотеки
watchEffect(() => {
  if (tabs[0]) {
    tabs[0].badge = gamesCount.value
  }
})

const filteredGames = computed(() => {
  return games.value.filter(game => {
    // Если в будущем добавим поле isFavorite в Rust, фильтрация тоже заработает
    if (activeTab.value === 'favorites' && !(game as any).isFavorite) return false
    if (
        searchQuery.value.trim() &&
        !game.title.toLowerCase().includes(searchQuery.value.toLowerCase())
    ) {
      return false
    }
    return true
  })
})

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

const filtersDrawerOpen = ref(false)
const personalizationDrawerOpen = ref(false)
</script>

<template>
  <Teleport to="#headbar-content-outlet">
    <div class="library-headbar-controls">
      <BaseSearchField v-model="searchQuery" class="flex-search" placeholder="Название игры, разработчик, издатель" />
      <BaseSegments v-model="activeTab" :items="tabs" />
      <LibraryControls
          v-model:sort-by="sortBy"
          :sort-options="sortOptions"
          @open-filters="filtersDrawerOpen = true"
          @open-personalization="personalizationDrawerOpen = true"
      />
    </div>
  </Teleport>

  <div class="library-view">
    <div v-if="filteredGames.length > 0" class="games-grid">
      <GameCard
          v-for="game in filteredGames"
          :key="game.id"
          :title="game.title"
          :cover="game.cover"
          :source="game.source"
          @click="handleGameClick(game.id)"
      />
    </div>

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

        <p class="text-caption ">Или просто перенесите файл в эту область</p>
      </div>
    </BaseDropZone>

    <BaseDrawer
        v-model:open="filtersDrawerOpen"
        title="Фильтры и сортировка"
    >
      <!-- Секции группировки, сортировки и источников -->
    </BaseDrawer>

    <BaseDrawer
        v-model:open="personalizationDrawerOpen"
        title="Персонализация"
    >
      <!-- Размер карточек, метки, кнопка при наведении -->
    </BaseDrawer>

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