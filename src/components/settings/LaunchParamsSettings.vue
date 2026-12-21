<script setup lang="ts">
import { onMounted, ref } from 'vue'
import { invoke } from '@tauri-apps/api/core'
import { useImportPreferences } from '@/composables/useImportPreferences'
import BaseCheckbox from '@/components/ui/BaseCheckbox.vue'

const { importThirdPartyGames } = useImportPreferences()
const launchOnStartup = ref(false)
const isLoading = ref(true)
const isSaving = ref(false)

async function loadAutostartState() {
  isLoading.value = true
  try {
    launchOnStartup.value = await invoke<boolean>('get_autostart_enabled')
  } catch (err) {
    console.error('Не удалось загрузить состояние автозапуска:', err)
  } finally {
    isLoading.value = false
  }
}

async function handleAutostartChange(nextValue: boolean) {
  const previousValue = !nextValue
  launchOnStartup.value = nextValue
  isSaving.value = true
  try {
    await invoke('set_autostart_enabled', { enabled: nextValue })
  } catch (err) {
    console.error('Не удалось обновить автозапуск:', err)
    launchOnStartup.value = previousValue
  } finally {
    isSaving.value = false
  }
}

onMounted(() => {
  loadAutostartState()
})
</script>

<template>
  <div class="settings-section">
    <div class="settings-group">
      <BaseCheckbox
          label="Автозапуск лаунчера при старте системы"
          :model-value="launchOnStartup"
          :disabled="isLoading || isSaving"
          @change="handleAutostartChange"
      />
      <BaseCheckbox
          v-model="importThirdPartyGames"
          label="Импорт установленных игр из сторонних лаунчеров"
      />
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