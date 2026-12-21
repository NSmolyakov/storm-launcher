import { ref, watch } from 'vue'

const STORAGE_KEY = 'storm_import_third_party_games'

function loadImportPreference(): boolean {
  try {
    return localStorage.getItem(STORAGE_KEY) !== 'false'
  } catch {
    return true
  }
}

const importThirdPartyGames = ref(loadImportPreference())

watch(importThirdPartyGames, (enabled) => {
  try {
    localStorage.setItem(STORAGE_KEY, String(enabled))
  } catch (err) {
    console.error('Не удалось сохранить настройки импорта:', err)
  }
}, { flush: 'sync' })

export function useImportPreferences() {
  return { importThirdPartyGames }
}
