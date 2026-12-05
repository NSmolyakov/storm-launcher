<template>
  <div class="game-cover" :style="{ aspectRatio }">
    <img v-if="computedCoverUrl" :src="computedCoverUrl" :alt="title" />
    <div v-else class="poster-placeholder">
      <span>{{ title }}</span>
    </div>
  </div>
</template>

<script setup lang="ts">
import { computed } from 'vue'
import { convertFileSrc } from '@tauri-apps/api/core'

const props = withDefaults(
    defineProps<{
      cover?: string | null
      title: string
      aspectRatio?: string
    }>(),
    {
      aspectRatio: '3 / 4',
    }
)

const computedCoverUrl = computed(() => {
  if (!props.cover) return ''
  if (
      props.cover.startsWith('asset://') ||
      props.cover.startsWith('http://') ||
      props.cover.startsWith('https://') ||
      props.cover.startsWith('data:') ||
      props.cover.startsWith('blob:')
  ) {
    return props.cover
  }
  return convertFileSrc(props.cover)
})
</script>

<style scoped>
.game-cover {
  position: relative;
  width: 100%;
  overflow: hidden;
  border-radius: var(--radius-default, 8px);
  background-color: var(--color-surface-medium);
}

.game-cover img {
  width: 100%;
  height: 100%;
  object-fit: cover;
  display: block;
}

.poster-placeholder {
  width: 100%;
  height: 100%;
  display: flex;
  align-items: center;
  justify-content: center;
  padding: 16px;
  text-align: center;
  font-size: var(--font-size-body-small);
  color: var(--color-text-default, #888);
  background: var(--color-surface-default, #1a1a1a);
}
</style>