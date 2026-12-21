<script setup lang="ts">
import { computed, onMounted, ref, watch } from 'vue'
import { invoke } from '@tauri-apps/api/core'

import BaseSearchField from '@/components/ui/BaseSearchField.vue'
import BaseSegments from '@/components/ui/BaseSegments.vue'
import DeleteCompatibilityLayerModal from '@/components/overlays/DeleteCompatibilityLayerModal.vue'
import CompatibilityLayerCard from '@/components/settings/CompatibilityLayerCard.vue'
import CompatibilityLayerDownloader from '@/components/settings/CompatibilityLayerDownloader.vue'
import { useDownloads } from '@/composables/useDownloads'
import {
  isExperimentalLayer,
  useCompatibilityPreferences,
} from '@/composables/useCompatibilityPreferences'

import type {
  CompatibilityLayer,
  CompatibilityLayerSource,
  RemoteCompatibilityLayer,
} from '@/types/compatibility'

type TypeTab = 'all' | 'cachyos' | 'ge' | 'steam' | 'wineland'
type StatusTab = 'all' | 'installed'

const activeTypeTab = ref<TypeTab>('all')
const typeTabs: Array<{ value: TypeTab; label: string }> = [
  { value: 'all', label: 'Все' },
  { value: 'cachyos', label: 'Proton CachyOS' },
  { value: 'ge', label: 'Proton-GE' },
  { value: 'steam', label: 'Steam' },
  { value: 'wineland', label: 'Wineland' },
]

const activeStatusTab = ref<StatusTab>('all')

const searchQuery = ref('')
const sortAscending = ref(false)
const isLoadingLocal = ref(false)
const isLoadingRemote = ref(false)
const remoteError = ref<string | null>(null)
const actionError = ref<string | null>(null)
const removingIds = ref<Set<string>>(new Set())
const layerToDelete = ref<CompatibilityLayer | null>(null)
const isDeletingLayer = computed(() => !!layerToDelete.value && removingIds.value.has(layerToDelete.value.id))

const compatibilityItems = ref<CompatibilityLayer[]>([])
const remoteItems = ref<RemoteCompatibilityLayer[]>([])

const {
  completedSequence,
  enqueueDownload,
  isDownloadPending,
} = useDownloads()

const { setDefaultLayerId, resolveDefaultLayerId } = useCompatibilityPreferences()

const installedCount = computed(() => compatibilityItems.value.length)

const statusTabs = computed<Array<{ value: StatusTab; label: string; badge?: number }>>(() => [
  { value: 'all', label: 'Все' },
  { value: 'installed', label: 'Установлено', badge: installedCount.value },
])

const effectiveDefaultId = computed(() => resolveDefaultLayerId(compatibilityItems.value))

function stripArchiveExtension(fileName: string): string {
  return fileName.replace(/\.(tar\.(gz|xz)|tgz|txz)$/i, '')
}

function getBaseName(filePath: string): string {
  const parts = filePath.split(/[/\\]/).filter(Boolean)
  return parts[parts.length - 1] ?? ''
}

function isReleaseInstalled(release: RemoteCompatibilityLayer): boolean {
  const normVersion = release.version.trim().toLowerCase()
  const normName = release.name.trim().toLowerCase()
  const assetStem = stripArchiveExtension(release.fileName).trim().toLowerCase()

  const matchedLocally = compatibilityItems.value.some((layer) => {
    const dirName = getBaseName(layer.path).toLowerCase()
    const layerName = layer.name.toLowerCase()
    const layerVersion = (layer.version ?? '').trim().toLowerCase()
    return (
      (normVersion &&
        (layerVersion === normVersion || dirName === normVersion || layerName === normVersion)) ||
      (assetStem && (dirName === assetStem || layerName === assetStem)) ||
      (normName && layerName === normName)
    )
  })

  return matchedLocally || release.installed
}

function sourceLabel(source: CompatibilityLayerSource): string {
  switch (source) {
    case 'storm':
      return 'Storm'
    case 'steam':
      return 'Steam'
    case 'heroic':
      return 'Heroic'
    case 'system':
      return 'Система'
  }
}

function matchesTypeTabLocal(layer: CompatibilityLayer, tab: TypeTab): boolean {
  if (tab === 'all') return true
  if (tab === 'steam') return layer.source === 'steam'
  if (tab === 'wineland') {
    return isExperimentalLayer(layer)
  }
  const family = (layer.family ?? '').toLowerCase()
  const haystack = `${layer.name} ${layer.id}`.toLowerCase()
  if (tab === 'cachyos') return family === 'cachyos' || haystack.includes('cachy')
  if (tab === 'ge') {
    return family === 'ge' || haystack.includes('ge-proton') || haystack.includes('proton-ge')
  }
  return true
}

function matchesTypeTabRemote(release: RemoteCompatibilityLayer, tab: TypeTab): boolean {
  if (tab === 'all') return true
  if (tab === 'steam') return false
  if (tab === 'wineland') return isExperimentalLayer(release)
  return release.family === tab
}

const filteredInstalledLayers = computed(() => {
  const query = searchQuery.value.trim().toLowerCase()
  const filtered = compatibilityItems.value.filter((layer) => {
    if (!matchesTypeTabLocal(layer, activeTypeTab.value)) return false
    if (query) {
      const target = `${layer.name} ${layer.info} ${sourceLabel(layer.source)} ${layer.family ?? ''}`.toLowerCase()
      if (!target.includes(query)) return false
    }
    return true
  })

  if (sortAscending.value) {
    return [...filtered].sort((a, b) => a.name.localeCompare(b.name))
  }
  return filtered
})

const filteredRemoteLayers = computed(() => {
  if (activeStatusTab.value === 'installed') {
    return []
  }

  const query = searchQuery.value.trim().toLowerCase()
  const filtered = remoteItems.value.filter((release) => {
    // Once installed locally, omit from downloader rows to avoid duplicate entries.
    if (isReleaseInstalled(release)) return false
    if (!matchesTypeTabRemote(release, activeTypeTab.value)) return false
    if (query) {
      const target = `${release.name} ${release.version} ${release.dateLabel} ${release.family}`.toLowerCase()
      if (!target.includes(query)) return false
    }
    return true
  })

  if (sortAscending.value) {
    return [...filtered].sort((a, b) => a.name.localeCompare(b.name))
  }
  return filtered
})

const fetchLayers = async () => {
  isLoadingLocal.value = true
  try {
    const result = await invoke<CompatibilityLayer[]>('get_compatibility_layers')
    compatibilityItems.value = result
    // Re-sync remote installed flags against actual local state after install/remove.
    remoteItems.value = remoteItems.value.map((release) => ({
      ...release,
      installed: false,
    }))
  } catch (error) {
    console.error('Ошибка при загрузке слоёв совместимости:', error)
  } finally {
    isLoadingLocal.value = false
  }
}

const fetchRemoteLayers = async () => {
  isLoadingRemote.value = true
  remoteError.value = null
  try {
    const result = await invoke<RemoteCompatibilityLayer[]>('fetch_remote_compatibility_layers')
    remoteItems.value = result
  } catch (error) {
    const message = error instanceof Error ? error.message : String(error)
    remoteError.value = message
    console.error('Ошибка при загрузке релизов совместимости:', error)
  } finally {
    isLoadingRemote.value = false
  }
}

const handleSelectDefault = (layerId: string) => {
  setDefaultLayerId(layerId)
}

const handleDownloadRelease = (release: RemoteCompatibilityLayer) => {
  if (isReleaseInstalled(release) || isDownloadPending(release.id)) return
  actionError.value = null

  enqueueDownload({
    id: release.id,
    title: release.name,
    date: release.dateLabel,
    sizeLabel: release.sizeLabel,
    kind: 'compatibility_layer',
    url: release.downloadUrl,
    fileName: release.fileName,
    sizeBytes: release.sizeBytes,
    version: release.version,
    family: release.family,
  })
}

const requestRemoveLayer = (layer: CompatibilityLayer) => {
  if (!layer.removable || removingIds.value.has(layer.id)) return
  if (layer.source !== 'storm') {
    void handleRemoveLayer(layer)
    return
  }
  layerToDelete.value = layer
}

const closeRemoveLayer = () => {
  if (!isDeletingLayer.value) layerToDelete.value = null
}

const confirmRemoveLayer = async () => {
  if (!layerToDelete.value || isDeletingLayer.value) return
  await handleRemoveLayer(layerToDelete.value)
  layerToDelete.value = null
}

const handleRemoveLayer = async (layer: CompatibilityLayer) => {
  if (!layer.removable || removingIds.value.has(layer.id)) return
  actionError.value = null

  const next = new Set(removingIds.value)
  next.add(layer.id)
  removingIds.value = next

  try {
    await invoke('remove_compatibility_layer', { layerId: layer.id })
    await fetchLayers()
    if (effectiveDefaultId.value && effectiveDefaultId.value !== layer.id) {
      setDefaultLayerId(effectiveDefaultId.value)
    }
  } catch (error) {
    const message = error instanceof Error ? error.message : String(error)
    actionError.value = message
  } finally {
    const cleaned = new Set(removingIds.value)
    cleaned.delete(layer.id)
    removingIds.value = cleaned
  }
}

const toggleSort = () => {
  sortAscending.value = !sortAscending.value
}

watch(completedSequence, () => {
  void fetchLayers()
})

onMounted(() => {
  void fetchLayers()
  void fetchRemoteLayers()
})
</script>

<template>
  <div class="compatibility-section">
    <!-- Верхняя панель фильтров и поиска -->
    <div class="compatibility-header">
      <div class="filters-row">
        <div class="filters-segments">
          <BaseSegments v-model="activeTypeTab" :items="typeTabs" />
          <BaseSegments v-model="activeStatusTab" :items="statusTabs" />
        </div>
        <div class="filters-right">
          <button
            type="button"
            class="sort-button"
            :class="{ 'is-active': sortAscending }"
            @click="toggleSort"
          >
            <img src="@/assets/icons/stylized/Sort-Stylized.svg" alt="Sort" />
            <span>{{ sortAscending ? 'По имени (А–Я)' : 'Сортировка' }}</span>
          </button>
        </div>
      </div>

      <!-- Поисковая строка -->
      <BaseSearchField
        v-model="searchQuery"
        placeholder="Название слоя совместимости, версии"
      />
    </div>

    <div v-if="actionError" class="status-notice is-error">
      <span>{{ actionError }}</span>
    </div>

    <div v-if="remoteError && activeStatusTab === 'all'" class="status-notice">
      <span>Не удалось загрузить список доступных версий: {{ remoteError }}</span>
      <button type="button" class="retry-link" @click="fetchRemoteLayers">
        Повторить
      </button>
    </div>

    <div v-if="activeTypeTab === 'wineland'" class="status-notice">
      <span>
        Proton Wineland — экспериментальный источник с нативной поддержкой Wayland.
      </span>
    </div>

    <DeleteCompatibilityLayerModal
      :is-open="!!layerToDelete"
      :layer-name="layerToDelete?.name ?? ''"
      :deleting="isDeletingLayer"
      @close="closeRemoveLayer"
      @confirm="confirmRemoveLayer"
    />

    <!-- Единый список карточек -->
    <div class="compatibility-list">
      <CompatibilityLayerCard
        v-for="item in filteredInstalledLayers"
        :key="item.id"
        :layer="item"
        :is-default="item.id === effectiveDefaultId"
        :selected="item.id === effectiveDefaultId"
        :removing="removingIds.has(item.id)"
        @select="handleSelectDefault"
        @remove="requestRemoveLayer"
      />

      <CompatibilityLayerDownloader
        v-for="release in filteredRemoteLayers"
        :key="release.id"
        :release="release"
        :installed="isReleaseInstalled(release)"
        :downloading="isDownloadPending(release.id)"
        @download="handleDownloadRelease"
      />

      <div
        v-if="!isLoadingLocal && !isLoadingRemote && filteredInstalledLayers.length === 0 && filteredRemoteLayers.length === 0"
        class="empty-list-state"
      >
        <p class="text-body-medium">Слои совместимости не найдены</p>
      </div>
    </div>
  </div>
</template>

<style scoped>
.compatibility-section {
  display: flex;
  flex-direction: column;
  gap: 20px;
  height: 100%;
  min-height: 0;
}

.compatibility-header {
  display: flex;
  flex-direction: column;
  gap: 16px;
}

.filters-row {
  display: flex;
  justify-content: space-between;
  align-items: center;
  gap: 12px;
  flex-wrap: wrap;
}

.filters-segments {
  display: flex;
  gap: 16px;
  flex-wrap: wrap;
}

.filters-right {
  display: flex;
  align-items: center;
  gap: 12px;
}

.sort-button {
  display: inline-flex;
  align-items: center;
  gap: 8px;
  background: var(--color-surface-soft);
  padding: 8px 12px;
  color: var(--color-text-default);
  font-size: var(--font-size-caption);
  font-family: inherit;
  cursor: pointer;
  transition: background-color 0.2s ease;
  border: none;
  border-radius: var(--radius-default);
}

.sort-button span {
  font-size: var(--font-size-caption);
  line-height: var(--line-height-caption);
}

.sort-button:hover,
.sort-button.is-active {
  background: rgba(255, 255, 255, 0.08);
}

.status-notice {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 12px;
  padding: 10px 14px;
  border-radius: var(--radius-default);
  background: var(--color-surface-soft);
  color: var(--color-text-secondary);
  font-size: var(--font-size-caption);
}

.status-notice span {
  font-size: var(--font-size-caption);
  line-height: var(--line-height-caption);
}

.status-notice.is-error {
  color: #f87171;
}

.retry-link {
  background: transparent;
  border: none;
  color: var(--color-surface-accent);
  font-family: inherit;
  font-size: var(--font-size-caption);
  cursor: pointer;
  padding: 0;
}

.compatibility-list {
  display: flex;
  flex-direction: column;
  gap: 12px;
  width: 100%;
  overflow-y: auto;
  padding-right: 4px;
  flex: 1;
}

.empty-list-state {
  display: flex;
  justify-content: center;
  padding: 32px 16px;
  color: var(--color-text-secondary);
}
</style>
