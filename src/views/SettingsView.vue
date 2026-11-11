<script setup lang="ts">
import { ref } from 'vue'
import BaseCheckbox from '@/components/ui/BaseCheckbox.vue'
import BaseInput from "@/components/ui/BaseInput.vue";
import BaseSelect from "@/components/ui/BaseSelect.vue";
import BaseTextArea from "@/components/ui/BaseTextArea.vue";

const nativeLaunchEnabled = ref(true)

const platformOptions = [
  { label: 'Windows', value: 'windows' },
  { label: 'Linux (Native)', value: 'linux' },
  { label: 'macOS', value: 'macos' }
]

const selectedPlatform = ref('windows')

const gameDescription = ref('')

</script>

<template>
  <div class="settings-view">
    <h1>Настройки</h1>

    <div class="settings-section">
      <BaseCheckbox
          v-model="nativeLaunchEnabled"
          label="Запускать нативную версию игры при наличии"
      />
      <BaseInput model-value="gameName" label="Название игры" placeholder="Название игры" />
      <BaseSelect v-model="selectedPlatform"
                  label="Платформа исходника"
                  :options="platformOptions" />
      <BaseTextArea
          v-model="gameDescription"
          label="Описание игры (необязательно)"
          placeholder="Описание игры (необязательно)"
      />
    </div>
  </div>
</template>

<style scoped>
.settings-view {
  display: flex;
  flex-direction: column;
  flex: 1;
  padding: 24px 32px;
  gap: 24px;
  overflow-y: auto;
  box-sizing: border-box;
}

.settings-section {
  display: flex;
  flex-direction: column;
  gap: 16px;
}
</style>