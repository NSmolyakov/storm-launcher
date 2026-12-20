<script setup lang="ts">
import {ref} from "vue";
import BaseCheckbox from "@/components/ui/BaseCheckbox.vue";

const launchOnStartup = ref(false)
</script>

<template>
  <div class="settings-section">
    <div class="settings-group">
      <BaseCheckbox
          label="Запускать лаунчер при запуске системы"
          v-model="launchOnStartup" />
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