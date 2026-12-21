<script setup lang="ts">
import { onMounted, onUnmounted } from 'vue'
import BaseModal from '@/components/ui/BaseModal.vue'
import BaseButton from '@/components/ui/BaseButton.vue'

const props = defineProps<{
  isOpen: boolean
  layerName: string
  deleting: boolean
}>()

const emit = defineEmits<{
  (e: 'close'): void
  (e: 'confirm'): void
}>()

function close() {
  if (!props.deleting) emit('close')
}

function onKeydown(event: KeyboardEvent) {
  if (props.isOpen && event.key === 'Escape') close()
}

onMounted(() => window.addEventListener('keydown', onKeydown))
onUnmounted(() => window.removeEventListener('keydown', onKeydown))
</script>

<template>
  <BaseModal
    :is-open="isOpen"
    :title="`Удалить «${layerName}»?`"
    max-width="520px"
    @close="close"
  >
    <BaseButton
      variant="secondary"
      size="lg"
      block
      icon-name="Basket"
      :disabled="deleting"
      @click="emit('confirm')"
    >
      Удалить слой совместимости
    </BaseButton>
  </BaseModal>
</template>
