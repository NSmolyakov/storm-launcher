<script setup lang="ts">
import { ref } from 'vue'
import BaseModal from '@/components/ui/BaseModal.vue'
import BaseInput from '@/components/ui/BaseInput.vue'
import BaseSelect from '@/components/ui/BaseSelect.vue'
import BaseTextArea from '@/components/ui/BaseTextArea.vue'
import BaseCheckbox from '@/components/ui/BaseCheckbox.vue'
import BaseButton from "@/components/ui/BaseButton.vue";

// Принимаем пропсы и эмиты для связи с App.vue
defineProps<{ isOpen: boolean }>()
const emit = defineEmits<{ (e: 'close'): void }>()

const gamePath = ref('')
const gameName = ref('')
const gameDescription = ref('')
const selectedPlatform = ref('windows')
const selectedProton = ref('cachyos')
const isFavorite = ref(true)

const platformOptions = [
  { label: 'Windows', value: 'windows' },
  { label: 'Linux (Native)', value: 'linux' }
]

const protonOptions = [
  { label: 'Proton Cachy OS latest', value: 'cachyos' }
]

const handleAddGame = () => {
  console.log('Игра добавлена!')
  emit('close')
}
</script>

<template>
  <BaseModal
      :is-open="isOpen"
      title="Добавление игры"
      @close="emit('close')"
  >
    <!-- Поля формы -->
    <BaseInput v-model="gamePath" label="Путь к игре" placeholder="home/admin/..." />

    <BaseSelect v-model="selectedPlatform" label="Платформа исходника" :options="platformOptions" />

    <BaseSelect v-model="selectedProton" label="Слой совместимости" :options="protonOptions" />

    <BaseInput v-model="gameName" label="Название игры" placeholder="Название игры" />

    <BaseTextArea v-model="gameDescription" label="Описание игры (необязательно)" placeholder="Описание игры (необязательно)" />

    <BaseCheckbox v-model="isFavorite" label="Добавить в избранное" />

    <!-- Футер -->
    <template #footer>
      <BaseButton
          class="footer-btn"
          variant="primary"
          size="lg"
          icon-name="Plus"
          @click="handleAddGame"
      >Добавить игру в библиотеку</BaseButton>
    </template>
  </BaseModal>
</template>

<style scoped>
.footer-btn{
  width: 100%;
}
</style>