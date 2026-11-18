<script setup lang="ts">
import { convertFileSrc } from '@tauri-apps/api/core'
import { computed } from "vue"

interface Props {
  title: string
  cover?: string | null
}

const props = defineProps<Props>()

const emit = defineEmits<{
  (e: 'click'): void
}>()

const computedCoverUrl = computed(() => {
  if (!props.cover) return ''
  return convertFileSrc(props.cover)
})

</script>

<template>
  <div class="game-card" @click="emit('click')">
    <div class="cover-wrapper">
      <img :src="computedCoverUrl" alt="Game Cover" />
    </div>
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
  /* Плавный переход для эффекта приподнятия и тени */
  transition: transform 0.25s cubic-bezier(0.2, 0, 0, 1),
  box-shadow 0.25s cubic-bezier(0.2, 0, 0, 1);
}

.cover-wrapper {
  position: relative;
  width: 100%;
  height: 100%;
}

.cover-wrapper img {
  width: 100%;
  height: 100%;
  object-fit: cover;
  display: block;
}

.game-card:hover {
  transform: translateY(-6px);
  box-shadow: 0 12px 24px rgba(0, 0, 0, 0.2);
}

/* Легкая подсветка границ при наведении (опционально, для стиля) */
.game-card:hover::after {
  content: '';
  position: absolute;
  inset: 0;
  border: 1px solid rgba(255, 255, 255, 0.25);
  border-radius: var(--radius-default, 8px);
  pointer-events: none;
}
</style>