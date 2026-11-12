<script setup lang="ts">
import { ref } from 'vue'

const emit = defineEmits<{
  (e: 'drop-file', files: FileList): void
}>()

const isDragging = ref(false)

const handleDragOver = (e: DragEvent) => {
  e.preventDefault()
  isDragging.value = true
}

const handleDragLeave = (e: DragEvent) => {
  e.preventDefault()
  isDragging.value = false
}

const handleDrop = (e: DragEvent) => {
  e.preventDefault()
  isDragging.value = false

  if (e.dataTransfer && e.dataTransfer.files && e.dataTransfer.files.length > 0) {
    emit('drop-file', e.dataTransfer.files)
  }
}
</script>

<template>
  <div
      class="base-drop-zone"
      :class="{ 'is-dragging': isDragging }"
      @dragover="handleDragOver"
      @dragleave="handleDragLeave"
      @drop="handleDrop"
  >
    <slot />
  </div>
</template>

<style scoped>
.base-drop-zone {
  display: flex;
  flex-direction: column;
  align-items: center;
  justify-content: center;
  width: 100%;
  height: 100%;
  min-height: 480px;
  border: 2px dashed var(--color-border-primary, #334155);
  border-radius: var(--radius-default, 8px);
  background-color: transparent;
  transition: all 0.2s ease;
  box-sizing: border-box;
  padding: 40px;
}

/* Состояние при перетаскивании файла над зоной */
.base-drop-zone.is-dragging {
  border-color: #3b82f6;
  background-color: rgba(59, 130, 246, 0.05);
}
</style>