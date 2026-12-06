<script setup lang="ts">
import { computed, onMounted, ref, watch } from 'vue'
import { invoke } from '@tauri-apps/api/core'

import BaseButton from '@/components/ui/BaseButton.vue'
import BaseSearchField from '@/components/ui/BaseSearchField.vue'
import BaseSegments from '@/components/ui/BaseSegments.vue'
import { useDownloads } from '@/composables/useDownloads'
import steamLogo from '@/assets/logos/Steam.svg'
import heroicLogo from '@/assets/logos/Heroic.svg'
import stormLogo from '@/assets/logos/Storm.svg'
import basketIcon from '@/assets/icons/stylized/Basket-Stylized.svg'
import downloadIcon from '@/assets/icons/stylized/Download-Stylized.svg'

import type {
  CompatibilityLayer,
  CompatibilityLayerSource,
  RemoteCompatibilityLayer,
} from '@/types/compatibility'

type TypeTab = 'all' | 'steam' | 'cachyos' | 'ge'
type StatusTab = 'all' | 'installed'

const activeTypeTab = ref<TypeTab>('all')
const typeTabs: Array<{ value: TypeTab; label: string }> = [
  { value: 'all', label: 'Все' },
  { value: 'steam', label: 'Steam' },
  { value: 'cachyos', label: 'Proton CachyOS' },
  { value: 'ge', label: 'Proton-GE' },
]

const activeStatusTab = ref<StatusTab>('all')
const statusTabs: Array<{ value: StatusTab; label: string }> = [
  { value: 'all', label: 'Все' },
  { value: 'installed', label: 'Установлено' },
]

const searchQuery = ref('')
const sortAscending = ref(false)
const isLoadingLocal = ref(false)
const isLoadingRemote = ref(false)
const remoteError = ref<string | null>(null)
const actionError = ref<string | null>(null)
const removingIds = ref<Set<string>>(new Set())

const compatibilityItems = ref<CompatibilityLayer[]>([])
const remoteItems = ref<RemoteCompatibilityLayer[]>([])

const { completedSequence, enqueueDownload, isDownloadPending } = useDownloads()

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

function sourceLogo(source: CompatibilityLayerSource): string {
  switch (source) {
    case 'steam':
      return steamLogo
    case 'heroic':
      return heroicLogo
    case 'storm':
    case 'system':
      return stormLogo
  }
}

function matchesTypeTabLocal(layer: CompatibilityLayer, tab: TypeTab): boolean {
  if (tab === 'all') return true
  if (tab === 'steam') return layer.source === 'steam'
  const haystack = `${layer.name} ${layer.id}`.toLowerCase()
  if (tab === 'cachyos') return haystack.includes('cachy')
  if (tab === 'ge') return haystack.includes('ge-proton') || haystack.includes('proton-ge')
  return true
}

function matchesTypeTabRemote(release: RemoteCompatibilityLayer, tab: TypeTab): boolean {
  if (tab === 'all') return true
  if (tab === 'steam') return false
  return release.family === tab
}

const filteredInstalledLayers = computed(() => {
  const query = searchQuery.value.trim().toLowerCase()
  const filtered = compatibilityItems.value.filter((layer) => {
    if (!matchesTypeTabLocal(layer, activeTypeTab.value)) return false
    if (query) {
      const target = `${layer.name} ${layer.info} ${sourceLabel(layer.source)}`.toLowerCase()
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
    if (!matchesTypeTabRemote(release, activeTypeTab.value)) return false
    if (query) {
      const target = `${release.name} ${release.version} ${release.dateLabel}`.toLowerCase()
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

const handleRemoveLayer = async (layer: CompatibilityLayer) => {
  if (!layer.removable || removingIds.value.has(layer.id)) return
  actionError.value = null

  const next = new Set(removingIds.value)
  next.add(layer.id)
  removingIds.value = next

  try {
    await invoke('remove_compatibility_layer', { layerId: layer.id })
    await fetchLayers()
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

    <!-- Список карточек -->
    <div class="compatibility-list">
      <!-- Установленные слои -->
      <div
        v-for="item in filteredInstalledLayers"
        :key="item.id"
        class="compatibility-card"
      >
        <div class="card-left">
          <button
            v-if="item.removable"
            type="button"
            class="action-icon-btn"
            title="Удалить слой совместимости"
            :disabled="removingIds.has(item.id)"
            @click="handleRemoveLayer(item)"
          >
            <img class="action-icon" :src="basketIcon" alt="Удалить" />
          </button>

          <span v-else class="source-icon" :title="sourceLabel(item.source)">
            <img :src="sourceLogo(item.source)" :alt="sourceLabel(item.source)" />
          </span>

          <div class="card-meta">
            <h3 class="item-title">{{ item.name }}</h3>
            <span class="item-details">{{ item.info }}</span>
          </div>
        </div>

        <div class="card-right">
          <span class="source-badge">{{ sourceLabel(item.source) }}</span>
          <span v-if="item.isDefault" class="default-badge">По умолчанию</span>
          <span v-else class="status-badge is-installed">Установлено</span>
        </div>
      </div>

      <!-- Доступные удалённые релизы -->
      <div
        v-for="release in filteredRemoteLayers"
        :key="release.id"
        class="compatibility-card"
      >
        <div class="card-left">
          <button
            v-if="!isReleaseInstalled(release) && !isDownloadPending(release.id)"
            type="button"
            class="action-icon-btn"
            title="Скачать"
            @click="handleDownloadRelease(release)"
          >
            <img class="action-icon" :src="downloadIcon" alt="Скачать" />
          </button>

          <span v-else class="source-icon is-muted">
            <img class="action-icon" :src="downloadIcon" alt="" />
          </span>

          <div class="card-meta">
            <h3 class="item-title">{{ release.name }}</h3>
            <span class="item-details">{{ release.dateLabel }} | {{ release.sizeLabel }}</span>
          </div>
        </div>

        <div class="card-right">
          <span v-if="isReleaseInstalled(release)" class="status-badge is-installed">
            Установлено
          </span>
          <span v-else-if="isDownloadPending(release.id)" class="status-badge is-queued">
            В очереди
          </span>
          <BaseButton
            v-else
            variant="primary"
            size="sm"
            @click="handleDownloadRelease(release)"
          >
            Скачать
          </BaseButton>
        </div>
      </div>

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
  gap: 16px;
  overflow-y: auto;
  padding-right: 4px;
  flex: 1;
}

.compatibility-card {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 16px;
  padding: 14px 16px;
  background: var(--color-surface-soft);
  border-radius: var(--radius-default);
  transition: background-color 0.2s ease;
}

.compatibility-card:hover {
  background: var(--color-surface-medium);
}

.card-left {
  display: flex;
  align-items: center;
  gap: 14px;
  min-width: 0;
  flex: 1;
}

.action-icon-btn,
.source-icon {
  width: 32px;
  height: 32px;
  display: inline-flex;
  align-items: center;
  justify-content: center;
  flex-shrink: 0;
}

.action-icon-btn {
  background: transparent;
  border: none;
  color: var(--color-text-secondary);
  cursor: pointer;
  padding: 4px;
  border-radius: var(--radius-default);
  transition: opacity 0.2s ease, background-color 0.2s ease;
}

.action-icon-btn:hover:not(:disabled) {
  background: rgba(255, 255, 255, 0.08);
}

.action-icon-btn:disabled {
  opacity: 0.45;
  cursor: not-allowed;
}

.source-icon img {
  width: 28px;
  height: 28px;
  object-fit: contain;
}

.source-icon.is-muted {
  opacity: 0.55;
}

.action-icon {
  width: 24px;
  height: 24px;
  object-fit: contain;
}

.card-meta {
  display: flex;
  flex-direction: column;
  gap: 6px;
  min-width: 0;
}

.item-title {
  color: var(--color-text-default);
  white-space: nowrap;
  overflow: hidden;
  text-overflow: ellipsis;
}

.item-details {
  font-size: var(--font-size-body-small);
  line-height: var(--line-height-body-small);
  color: var(--color-text-secondary);
}

.card-right {
  display: flex;
  align-items: center;
  gap: 10px;
  flex-shrink: 0;
}

.source-badge {
  padding: 4px 10px;
  border-radius: var(--radius-default);
  background: rgba(255, 255, 255, 0.06);
  color: var(--color-text-secondary);
  font-size: var(--font-size-caption);
  line-height: var(--line-height-caption);
}

.default-badge {
  padding: 4px 10px;
  border-radius: var(--radius-default);
  background: var(--color-surface-accent);
  color: var(--color-text-inverse);
  font-size: var(--font-size-caption);
  line-height: var(--line-height-caption);
}

.status-badge {
  padding: 4px 10px;
  border-radius: var(--radius-default);
  font-size: var(--font-size-caption);
  line-height: var(--line-height-caption);
}

.status-badge.is-installed {
  background: rgba(255, 255, 255, 0.1);
  color: var(--color-text-default);
}

.status-badge.is-queued {
  background: rgba(74, 147, 253, 0.18);
  color: var(--color-surface-accent);
}

.empty-list-state {
  display: flex;
  justify-content: center;
  padding: 32px 16px;
  color: var(--color-text-secondary);
}
</style>
