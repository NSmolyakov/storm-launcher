<script setup lang="ts">
import { ref, computed } from 'vue'
import BaseSearchField from '@/components/ui/BaseSearchField.vue'
import BaseSegments from '@/components/ui/BaseSegments.vue'
import GameCard from '@/components/ui/GameCard.vue'
import LibraryControls from "@/components/shell/LibraryControls.vue";
import { useRouter } from 'vue-router'
import BaseDropZone from "@/components/ui/BaseDropZone.vue";
import BaseButton from "@/components/ui/BaseButton.vue";

const router = useRouter()

const searchQuery = ref('')
const activeTab = ref('all')

const tabs = [
  { value: 'all', label: 'Все', badge: 3 },
  { value: 'favorites', label: 'Избранное', badge: 1 },
]

// Поставь здесь [] чтобы протестировать пустое состояние библиотеки
const games = ref([
  { id: 1, title: 'Astral Nomad', cover: 'https://images.unsplash.com/photo-1534447677768-be436bb09401?w=500&auto=format&fit=crop&q=60', isFavorite: true, isInstalled: true },
  { id: 2, title: 'Cyberpunk 2077', cover: 'https://images.unsplash.com/photo-1542751371-adc38448a05e?w=500&auto=format&fit=crop&q=60', isFavorite: true, isInstalled: true },
  { id: 3, title: 'Hades II', cover: 'https://images.unsplash.com/photo-1538481199705-c710c4e965fc?w=500&auto=format&fit=crop&q=60', isFavorite: false, isInstalled: true },
  { id: 4, title: 'Elden Ring', cover: 'https://images.unsplash.com/photo-1618005182384-a83a8bd57fbe?w=500&auto=format&fit=crop&q=60', isFavorite: true, isInstalled: true },
  { id: 5, title: 'Baldur’s Gate 3', cover: 'https://images.unsplash.com/photo-1550745165-9bc0b252726f?w=500&auto=format&fit=crop&q=60', isFavorite: true, isInstalled: false },
  { id: 6, title: 'Death Stranding', cover: 'https://images.unsplash.com/photo-1518709268805-4e9042af9f23?w=500&auto=format&fit=crop&q=60', isFavorite: false, isInstalled: true },
  { id: 7, title: 'Control', cover: 'https://images.unsplash.com/photo-1579546929518-9e396f3cc809?w=500&auto=format&fit=crop&q=60', isFavorite: false, isInstalled: false },
  { id: 8, title: 'Alan Wake 2', cover: 'https://images.unsplash.com/photo-1509198397868-475647b2a1e5?w=500&auto=format&fit=crop&q=60', isFavorite: false, isInstalled: true },
  { id: 9, title: 'Hollow Knight: Silksong', cover: 'https://images.unsplash.com/photo-1551103782-8ab07afd45c1?w=500&auto=format&fit=crop&q=60', isFavorite: true, isInstalled: false },
  { id: 10, title: 'DOOM Eternal', cover: 'https://images.unsplash.com/photo-1563089145-599997674d42?w=500&auto=format&fit=crop&q=60', isFavorite: false, isInstalled: true },
  { id: 11, title: 'God of War Ragnarök', cover: 'https://images.unsplash.com/photo-1607604276583-eef5d076aa5f?w=500&auto=format&fit=crop&q=60', isFavorite: true, isInstalled: true },
  { id: 12, title: 'Red Dead Redemption 2', cover: 'https://images.unsplash.com/photo-1533158307587-828f0a76ef46?w=500&auto=format&fit=crop&q=60', isFavorite: true, isInstalled: true }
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

const handleFileDrop = (files: FileList) => {
  console.log('Файл перетащен:', files[0]?.name)
}

const openAddGameModal = () => {
  console.log('Открыть модалку добавления игры')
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