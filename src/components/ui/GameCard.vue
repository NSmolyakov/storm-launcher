<script setup lang="ts">
import { computed } from 'vue'
import GameCover from './GameCover.vue'
import steamLogo from '@/assets/logos/Steam.svg'
import epicLogo from '@/assets/logos/Epic.svg'
import heroicLogo from '@/assets/logos/Heroic.svg'
import gogLogo from '@/assets/logos/GOG.svg'
import heartIcon from '@/assets/icons/stylized/Heart-Stylized.svg'

const props = withDefaults(defineProps<{
  title: string
  cover?: string | null
  source?: string | null
  isFavorite?: boolean
  showSourceMark?: boolean
  showFavoriteMark?: boolean
}>(), {
  isFavorite: false,
  showSourceMark: true,
  showFavoriteMark: false,
})

const emit = defineEmits<{
  (e: 'click'): void
}>()

const sourceMark = computed(() => {
  const value = props.source?.toLowerCase().trim() ?? ''
  if (!value || value === 'local') return null

  if (value.includes('steam')) {
    return { src: steamLogo, alt: 'steam' }
  }
  if (value.includes('heroic')) {
    return { src: heroicLogo, alt: 'heroic' }
  }
  if (value.includes('epic')) {
    return { src: epicLogo, alt: 'epic' }
  }
  if (value.includes('gog')) {
    return { src: gogLogo, alt: 'gog' }
  }

  return null
})
</script>

<template>
  <div class="game-card" @click="emit('click')">
    <div v-if="showFavoriteMark && isFavorite" class="game-favorite-mark">
      <img :src="heartIcon" alt="Избранное" />
    </div>
    <div v-if="showSourceMark && sourceMark" class="game-source-mark">
      <img :src="sourceMark.src" :alt="sourceMark.alt" />
    </div>
    <GameCover :cover="cover" :title="title" aspect-ratio="3 / 4" />
    <div class="poster-glow"></div>
  </div>
</template>

<style scoped>
.game-card {
  position: relative;
  border-radius: var(--radius-default, 8px);
  overflow: hidden;
  cursor: pointer;
  user-select: none;
  background-color: var(--color-surface-medium);
  transition: transform 0.25s cubic-bezier(0.2, 0, 0, 1),
  box-shadow 0.25s cubic-bezier(0.2, 0, 0, 1);
}

.game-card:hover {
  transform: translateY(-6px);
  box-shadow: 0 12px 24px rgba(0, 0, 0, 0.2);
}

.game-card:hover::after {
  content: '';
  position: absolute;
  inset: 0;
  border: 1px solid rgba(255, 255, 255, 0.15);
  border-radius: var(--radius-default, 8px);
  pointer-events: none;
}

.game-favorite-mark {
  position: absolute;
  top: 0;
  left: 0;
  width: 36px;
  height: 36px;
  display: flex;
  align-items: center;
  justify-content: center;
  background: var(--color-surface-strong);
  border-radius: 0 0 8px 0;
  z-index: 1;
  pointer-events: none;
}

.game-favorite-mark img {
  width: 24px;
  height: 24px;
}

.game-source-mark {
  position: absolute;
  top:0;
  right: 0;
  width: 36px;
  height: 36px;
  display: flex;
  align-items: center;
  justify-content: center;
  background: var(--color-surface-strong);
  border-radius: 0 0 0 8px;
  z-index: 1;
}

.game-source-mark img {
  width: 28px;
  height: 28px;
}
</style>