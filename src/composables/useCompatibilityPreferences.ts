import { ref } from 'vue'
import type { CompatibilityLayer } from '@/types/compatibility'

const DEFAULT_LAYER_STORAGE_KEY = 'storm_default_compatibility_layer_id'

function readStoredDefaultLayerId(): string | null {
  try {
    const value = localStorage.getItem(DEFAULT_LAYER_STORAGE_KEY)
    return value && value.trim().length > 0 ? value.trim() : null
  } catch {
    return null
  }
}

const defaultLayerId = ref<string | null>(readStoredDefaultLayerId())

function writeStoredDefaultLayerId(id: string | null) {
  try {
    if (id && id.trim().length > 0) {
      localStorage.setItem(DEFAULT_LAYER_STORAGE_KEY, id.trim())
    } else {
      localStorage.removeItem(DEFAULT_LAYER_STORAGE_KEY)
    }
  } catch {
    // Ignore storage errors (e.g., private mode / quota)
  }
}

export function isExperimentalLayer(layer: {
  experimental?: boolean
  family?: string
  name?: string
}): boolean {
  if (layer.experimental) return true
  const family = (layer.family ?? '').toLowerCase()
  if (family === 'wineland') return true
  const name = (layer.name ?? '').toLowerCase()
  return name.includes('wineland') || name.includes('salkim')
}

export function useCompatibilityPreferences() {
  const setDefaultLayerId = (id: string | null) => {
    defaultLayerId.value = id && id.trim().length > 0 ? id.trim() : null
    writeStoredDefaultLayerId(defaultLayerId.value)
  }

  /**
   * Resolves the effective default layer from installed layers without ever
   * auto-promoting an experimental build (e.g. Proton Wineland) to default.
   */
  const resolveDefaultLayerId = (layers: CompatibilityLayer[]): string | null => {
    if (layers.length === 0) return null

    const storedId = defaultLayerId.value
    if (storedId && layers.some((layer) => layer.id === storedId)) {
      return storedId
    }

    const backendDefault = layers.find(
      (layer) => layer.isDefault && !isExperimentalLayer(layer)
    )
    if (backendDefault) {
      return backendDefault.id
    }

    const firstStable = layers.find((layer) => !isExperimentalLayer(layer))
    if (firstStable) {
      return firstStable.id
    }

    return layers[0].id
  }

  return {
    defaultLayerId,
    setDefaultLayerId,
    resolveDefaultLayerId,
  }
}
