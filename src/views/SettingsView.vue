<script setup lang="ts">
import { ref } from 'vue'
import BaseCheckbox from '@/components/ui/BaseCheckbox.vue'
import BaseInput from "@/components/ui/BaseInput.vue";

const nativeLaunchEnabled = ref(true)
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