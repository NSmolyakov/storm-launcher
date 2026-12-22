<script setup lang="ts">
import { computed, onMounted } from 'vue'
import { useRouter } from 'vue-router'
import { useGames } from '../composables/useGames'
import BaseSearchField from '@/components/ui/BaseSearchField.vue'
import BaseSegments from '@/components/ui/BaseSegments.vue'
import GameCard from '@/components/ui/GameCard.vue'
import LibraryControls from '@/components/shell/LibraryControls.vue'
import BaseDropZone from '@/components/ui/BaseDropZone.vue'
import BaseButton from '@/components/ui/BaseButton.vue'
import BaseEmptyState from '@/components/ui/BaseEmptyState.vue'
import LibraryFiltersDrawer from '@/components/overlays/LibraryFiltersDrawer.vue'
import { useAddGameModal, useLibraryFilters, useLibraryPersonalization } from '@/composables/library'
import LibraryPersonalizationDrawer from '@/components/overlays/LibraryPersonalizationDrawer.vue'
import type { LibraryTab } from '@/types/library'

const router = useRouter()
const { games, gamesCount, favoritesCount, filteredGames, groupedGames, fetchGames } = useGames()
const { searchQuery, activeTab } = useLibraryFilters()
const { personalizationSettings } = useLibraryPersonalization()
const { openAddGameModal } = useAddGameModal()

const tabs = computed<Array<{ value: LibraryTab; label: string; badge: number }>>(() => [
  { value: 'all', label: 'Все', badge: gamesCount.value },
  { value: 'favorites', label: 'Избранное', badge: favoritesCount.value },
])

const handleGameClick = (id: string) => {
  router.push({
    name: 'game-detail',
    params: { id },
  })
}

const handleFileDrop = () => {
  openAddGameModal()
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
      <LibraryControls />
    </div>
  </Teleport>

  <div class="library-view">
    <template v-if="filteredGames.length > 0">
      <template v-if="groupedGames.shouldSeparateFavorites">
        <section v-if="groupedGames.favorites.length > 0" class="library-group">
          <h3 class="library-group-title">
            Избранное ({{ groupedGames.favorites.length }})
          </h3>
          <div
              class="games-grid"
              :class="{ 'games-grid--large': personalizationSettings.cardSize === 'large' }"
          >
            <GameCard
                v-for="game in groupedGames.favorites"
                :key="game.id"
                :title="game.title"
                :cover="game.cover"
                :source="game.source"
                :is-favorite="game.isFavorite"
                :show-source-mark="personalizationSettings.showLauncherMarks"
                :show-favorite-mark="personalizationSettings.showFavoriteMarks"
                @click="handleGameClick(game.id)"
            />
          </div>
        </section>

        <section v-if="groupedGames.others.length > 0" class="library-group">
          <h3 class="library-group-title">
            Без категории ({{ groupedGames.others.length }})
          </h3>
          <div
              class="games-grid"
              :class="{ 'games-grid--large': personalizationSettings.cardSize === 'large' }"
          >
            <GameCard
                v-for="game in groupedGames.others"
                :key="game.id"
                :title="game.title"
                :cover="game.cover"
                :source="game.source"
                :is-favorite="game.isFavorite"
                :show-source-mark="personalizationSettings.showLauncherMarks"
                :show-favorite-mark="personalizationSettings.showFavoriteMarks"
                @click="handleGameClick(game.id)"
            />
          </div>
        </section>
      </template>

      <div
          v-else
          class="games-grid"
          :class="{ 'games-grid--large': personalizationSettings.cardSize === 'large' }"
      >
        <GameCard
            v-for="game in filteredGames"
            :key="game.id"
            :title="game.title"
            :cover="game.cover"
            :source="game.source"
            :is-favorite="game.isFavorite"
            :show-source-mark="personalizationSettings.showLauncherMarks"
            :show-favorite-mark="personalizationSettings.showFavoriteMarks"
            @click="handleGameClick(game.id)"
        />
      </div>
    </template>

    <BaseDropZone v-else-if="games.length === 0" @drop-file="handleFileDrop">
      <div class="empty-state-content">
        <img src="@/assets/icons/stylized/Computer-Stylized.svg" class="empty-icon" alt="Empty Library" />
       <div class="empty-state-text">
         <h3>Библиотека пуста</h3>
         <p class="empty-subtitle text-body-medium">Давай в неё что-нибудь добавим</p>
       </div>
        <BaseButton
            variant="primary"
            size="lg"
            icon-name="Plus"
            block
            @click="openAddGameModal"
        >
          Добавить игру
        </BaseButton>

        <p class="text-caption">Или просто перенеси файл-установщик в эту область</p>
      </div>
    </BaseDropZone>

    <BaseEmptyState
        v-else
        title="Ничего не найдено"
        :description="'Попробуй изменить запрос\nили сбросить фильтры'"
    >
      <template #icon>
        <img src="@/assets/icons/stylized/Search-Stylized.svg" alt="" />
      </template>
    </BaseEmptyState>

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

.games-grid--large {
  grid-template-columns: repeat(auto-fill, minmax(252px, 1fr));
  gap: 20px;
}

.empty-state-content {
  max-width: 320px;
  display: flex;
  flex-direction: column;
  align-items: center;
  text-align: center;
  color: var(--color-text-default);
  gap: 24px;
}

.empty-state-text{
  display: flex;
  flex-direction: column;
  gap: 12px;
}

.empty-icon {
  width: 120px;
  height: 120px;
}
</style>