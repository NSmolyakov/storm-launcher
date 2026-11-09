<script setup lang="ts">
interface Props {
  title: string
  coverUrl: string
}

defineProps<Props>()

const emit = defineEmits<{
  (e: 'click'): void
}>()
</script>

<template>
  <div class="game-card" @click="emit('click')">
    <div class="poster-wrapper">
      <img :src="coverUrl" :alt="title" class="poster-image" />
      <div class="poster-glow"></div>
    </div>
  </div>
</template>

<style scoped>
.game-card {
  position: relative;
  min-width: 210px;
  min-height: 274px;
  border-radius: var(--radius-default, 8px);
  overflow: hidden;
  cursor: pointer;
  user-select: none;
  background-color: var(--color-surface-medium);
  /* Плавный переход для эффекта приподнятия и тени */
  transition: transform 0.25s cubic-bezier(0.2, 0, 0, 1),
  box-shadow 0.25s cubic-bezier(0.2, 0, 0, 1);
}

.poster-wrapper {
  position: relative;
  width: 100%;
  height: 100%;
}

.poster-image {
  width: 100%;
  height: 100%;
  object-fit: cover;
  display: block;
}

/* Эффект ховера: приподнимаем карточку через transform,
   чтобы соседи по сетке вообще никак не смещались! */
.game-card:hover {
  transform: translateY(-6px);
  box-shadow: 0 12px 24px rgba(0, 0, 0, 0.2);
}

/* Легкая подсветка границ при наведении (опционально, для стиля) */
.game-card:hover::after {
  content: '';
  position: absolute;
  inset: 0;
  border: 1px solid rgba(255, 255, 255, 0.15);
  border-radius: var(--radius-default, 8px);
  pointer-events: none;
}
</style>