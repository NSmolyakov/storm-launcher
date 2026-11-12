<script setup lang="ts">
import { ref, computed } from 'vue'
import BaseSearchField from '@/components/ui/BaseSearchField.vue'
import BaseSegments from '@/components/ui/BaseSegments.vue'
import GameCard from '@/components/ui/GameCard.vue'
import LibraryControls from "@/components/shell/LibraryControls.vue";
import { useRouter } from 'vue-router'

const router = useRouter()

const searchQuery = ref('')
const activeTab = ref('all')

const tabs = [
  { value: 'all', label: 'Все', badge: 3 },
  { value: 'favorites', label: 'Избранное', badge: 1 },
]

const games = ref([
  { id: 1, title: 'Astral Nomad', cover: 'https://images.unsplash.com/photo-1534447677768-be436bb09401?w=500&auto=format&fit=crop&q=60', isFavorite: true, isInstalled: true },
  { id: 2, title: 'Cyberpunk 2077', cover: 'https://images.unsplash.com/photo-1542751371-adc38448a05e?w=500&auto=format&fit=crop&q=60', isFavorite: false, isInstalled: true },
  { id: 3, title: 'Hades II', cover: 'https://images.unsplash.com/photo-1538481199705-c710c4e965fc?w=500&auto=format&fit=crop&q=60', isFavorite: false, isInstalled: false },
  { id: 4, title: 'Astral Nomad', cover: 'https://images.unsplash.com/photo-1534447677768-be436bb09401?w=500&auto=format&fit=crop&q=60', isFavorite: true, isInstalled: true },
  { id: 5, title: 'Cyberpunk 2077', cover: 'https://images.unsplash.com/photo-1542751371-adc38448a05e?w=500&auto=format&fit=crop&q=60', isFavorite: false, isInstalled: true },
  { id: 6, title: 'Hades II', cover: 'https://images.unsplash.com/photo-1538481199705-c710c4e965fc?w=500&auto=format&fit=crop&q=60', isFavorite: false, isInstalled: false },
  { id: 7, title: 'Astral Nomad', cover: 'https://images.unsplash.com/photo-1534447677768-be436bb09401?w=500&auto=format&fit=crop&q=60', isFavorite: true, isInstalled: true },
  { id: 8, title: 'Cyberpunk 2077', cover: 'https://images.unsplash.com/photo-1542751371-adc38448a05e?w=500&auto=format&fit=crop&q=60', isFavorite: false, isInstalled: true },
  { id: 9, title: 'Hades II', cover: 'https://images.unsplash.com/photo-1538481199705-c710c4e965fc?w=500&auto=format&fit=crop&q=60', isFavorite: false, isInstalled: false },
  { id: 10, title: 'Astral Nomad', cover: 'https://images.unsplash.com/photo-1534447677768-be436bb09401?w=500&auto=format&fit=crop&q=60', isFavorite: true, isInstalled: true },
  { id: 11, title: 'Cyberpunk 2077', cover: 'https://images.unsplash.com/photo-1542751371-adc38448a05e?w=500&auto=format&fit=crop&q=60', isFavorite: false, isInstalled: true },
  { id: 12, title: 'Hades II', cover: 'https://images.unsplash.com/photo-1538481199705-c710c4e965fc?w=500&auto=format&fit=crop&q=60', isFavorite: false, isInstalled: false },
  { id: 13, title: 'Astral Nomad', cover: 'https://images.unsplash.com/photo-1534447677768-be436bb09401?w=500&auto=format&fit=crop&q=60', isFavorite: true, isInstalled: true },
  { id: 14, title: 'Cyberpunk 2077', cover: 'https://images.unsplash.com/photo-1542751371-adc38448a05e?w=500&auto=format&fit=crop&q=60', isFavorite: false, isInstalled: true },
  { id: 15, title: 'Hades II', cover: 'https://images.unsplash.com/photo-1538481199705-c710c4e965fc?w=500&auto=format&fit=crop&q=60', isFavorite: false, isInstalled: false },
  { id: 16, title: 'Astral Nomad', cover: 'https://images.unsplash.com/photo-1534447677768-be436bb09401?w=500&auto=format&fit=crop&q=60', isFavorite: true, isInstalled: true },
  { id: 17, title: 'Cyberpunk 2077', cover: 'https://images.unsplash.com/photo-1542751371-adc38448a05e?w=500&auto=format&fit=crop&q=60', isFavorite: false, isInstalled: true },
  { id: 18, title: 'Hades II', cover: 'https://images.unsplash.com/photo-1538481199705-c710c4e965fc?w=500&auto=format&fit=crop&q=60', isFavorite: false, isInstalled: false },
  { id: 19, title: 'Astral Nomad', cover: 'https://images.unsplash.com/photo-1534447677768-be436bb09401?w=500&auto=format&fit=crop&q=60', isFavorite: true, isInstalled: true },
  { id: 20, title: 'Cyberpunk 2077', cover: 'https://images.unsplash.com/photo-1542751371-adc38448a05e?w=500&auto=format&fit=crop&q=60', isFavorite: false, isInstalled: true },
  { id: 21, title: 'Hades II', cover: 'https://images.unsplash.com/photo-1538481199705-c710c4e965fc?w=500&auto=format&fit=crop&q=60', isFavorite: false, isInstalled: false },
  { id: 22, title: 'Astral Nomad', cover: 'https://images.unsplash.com/photo-1534447677768-be436bb09401?w=500&auto=format&fit=crop&q=60', isFavorite: true, isInstalled: true },
  { id: 23, title: 'Cyberpunk 2077', cover: 'https://images.unsplash.com/photo-1542751371-adc38448a05e?w=500&auto=format&fit=crop&q=60', isFavorite: false, isInstalled: true },
  { id: 24, title: 'Hades II', cover: 'https://images.unsplash.com/photo-1538481199705-c710c4e965fc?w=500&auto=format&fit=crop&q=60', isFavorite: false, isInstalled: false },
])

const filteredGames = computed(() => {
  return games.value.filter(game => {
    if (activeTab.value === 'favorites' && !game.isFavorite) return false
    if (activeTab.value === 'installed' && !game.isInstalled) return false
    if (searchQuery.value.trim() && !game.title.toLowerCase().includes(searchQuery.value.toLowerCase())) return false
    return true
  })
})

const handleGameClick = (gameId: number) => {
  router.push({ name: 'game-detail', params: { id: gameId } })
}
</script>

<template>
  <Teleport to="#headbar-content-outlet">
    <div class="library-headbar-controls">
      <BaseSearchField v-model="searchQuery" class="flex-search" placeholder="Название игры, разработчик, издатель" />
      <BaseSegments v-model="activeTab" :items="tabs" />
      <LibraryControls />
    </div>
  </Teleport>

  <div class="library-view">
    <div v-if="filteredGames.length > 0" class="games-grid">
      <GameCard
          v-for="game in filteredGames"
          :key="game.id"
          :title="game.title"
          :coverUrl="game.cover"
          @click="handleGameClick(game.id)"
      />
    </div>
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
  scrollbar-width: none;
}

.games-grid {
  display: grid;
  grid-template-columns: repeat(7, minmax(210px, 1fr));
  gap: 16px;
  width: 100%;
}

.empty-state {
  display: flex;
  align-items: center;
  justify-content: center;
  height: 200px;
  color: var(--color-text-secondary);
}
</style>