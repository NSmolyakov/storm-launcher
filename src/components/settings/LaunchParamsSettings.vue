<script setup lang="ts">
import {ref} from "vue";
import BaseCheckbox from "@/components/ui/BaseCheckbox.vue";

const launchOnStartup = ref(true)
const startMinimized = ref(false)
</script>

<template>
  <div class="settings-section">
    <div class="settings-group">
      <BaseCheckbox
          label="Запускать лаунчер при запуске системы"
          v-model="launchOnStartup" />
      <BaseCheckbox
          label="Запускать в свёрнутом виде"
          v-model="startMinimized" />
    </div>
  </div>
</template>

<style scoped>
.settings-section {
  display: flex;
  flex-direction: column;
  gap: 24px;
}

.settings-group {
  display: flex;
  flex-direction: column;
  gap: 16px;
}

</style>