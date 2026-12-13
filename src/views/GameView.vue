<script setup lang="ts">
import { computed, onMounted, onUnmounted, ref, watch } from 'vue'
import { useRoute, useRouter } from 'vue-router'
import { invoke } from '@tauri-apps/api/core'
import { listen, type UnlistenFn } from '@tauri-apps/api/event'
import { useGames, type LibraryGame } from '@/composables/useGames'
import { useDownloads } from '@/composables/useDownloads'
import { resolveGameSource } from '@/utils/gameSource'
import BaseButton from '@/components/ui/BaseButton.vue'
import GameCover from '@/components/ui/GameCover.vue'
import GameSettingsDrawer, {
  type GameSettingsFocusField,
} from '@/components/overlays/GameSettingsDrawer.vue'
import type { CompatibilityLayer } from '@/types/compatibility'
import type { DownloadItem } from '@/types/downloads'

interface LaunchStepDisplay {
  title: string
  subtitle: string
  progress: number
}

interface LaunchProgressPayload {
  gameId: string
  stage: string
  progress: number
  title: string
  subtitle: string
  nextStep?: LaunchStepDisplay | null
}

interface LaunchStartedPayload {
  gameId: string
  title: string
  subtitle: string
}

interface LaunchErrorPayload {
  gameId: string
  stage: string
  stepTitle: string
  error: string
}

const route = useRoute()
const router = useRouter()
const {
  games,
  isLoading,
  fetchGames,
  getGameById,
  toggleFavorite,
  updateGameSettings,
  isGameInstalling,
  runGameInstaller,
} = useGames()
const { downloads, completedSequence } = useDownloads()

const compatibilityLayers = ref<CompatibilityLayer[]>([])
const layersLoaded = ref(false)
const isLaunching = ref(false)
const launchError = ref<{ step?: string; message: string } | null>(null)
const waitingDownloadId = ref<string | null>(null)
const waitingDownloadAction = ref<'launch' | 'install'>('launch')
const currentLaunchStep = ref<LaunchStepDisplay>({
  title: 'Подготовка к запуску',
  subtitle: '',
  progress: 0,
})
const nextLaunchStep = ref<LaunchStepDisplay | null>(null)

let launchResetTimer: ReturnType<typeof setTimeout> | null = null
const unlistenCallbacks: UnlistenFn[] = []

const isGameSettingsDrawerOpen = ref(false)
const settingsFocusField = ref<GameSettingsFocusField>(null)

const gameId = computed(() => {
  const param = route.params.id
  if (Array.isArray(param)) return param[0] ?? ''
  return typeof param === 'string' ? param : ''
})

function clearLaunchResetTimer() {
  if (launchResetTimer) {
    clearTimeout(launchResetTimer)
    launchResetTimer = null
  }
}

function resetLaunchState() {
  clearLaunchResetTimer()
  isLaunching.value = false
  launchError.value = null
  waitingDownloadId.value = null
  waitingDownloadAction.value = 'launch'
  nextLaunchStep.value = null
}

watch(gameId, () => {
  resetLaunchState()
})

const matchedGame = computed(() => {
  if (!gameId.value) return undefined
  return getGameById(gameId.value)
})

function sanitizeGameId(id: string): string {
  const cleaned = id.trim().replace(/[^a-zA-Z0-9._-]/g, '_').replace(/^\.+|\.+$/g, '')
  return cleaned || 'default'
}

function getExecutableName(path: string): string {
  const parts = path.split(/[/\\]/).filter(Boolean)
  return parts[parts.length - 1] ?? path
}

function isWindowsGame(item: Pick<LibraryGame, 'platform' | 'executablePath'>): boolean {
  if (item.platform?.toLowerCase() === 'windows') return true
  return /\.(exe|msi|bat)$/i.test(item.executablePath.trim())
}

const defaultCompatibilityLayer = computed<CompatibilityLayer | null>(() => {
  return (
    compatibilityLayers.value.find((layer) => layer.isDefault) ??
    compatibilityLayers.value[0] ??
    null
  )
})

const selectedCompatibilityLayer = computed<CompatibilityLayer | null>(() => {
  const configured = matchedGame.value?.compatibilityLayer?.trim()
  if (configured) {
    const matched = compatibilityLayers.value.find(
      (layer) => layer.id === configured || layer.name === configured
    )
    if (matched) return matched
  }
  return defaultCompatibilityLayer.value
})

const game = computed(() => {
  const base = matchedGame.value
  const windowsGame = base ? isWindowsGame(base) : false
  const prefixSubpath = `StormLauncher/Prefixes/${sanitizeGameId(base?.id ?? gameId.value)}`
  const configuredLayer = base?.compatibilityLayer?.trim()
  const resolvedLayerName =
    selectedCompatibilityLayer.value?.name ??
    (configuredLayer || 'Не выбран')
  const rawArgs = base?.launchArgs?.trim()

  return {
    id: base?.id ?? gameId.value,
    title: base?.title ?? 'Неизвестная игра',
    cover: base?.cover ?? null,
    executablePath: base?.executablePath ?? '',
    installerPath: base?.installerPath ?? '',
    discoveredExes: base?.discoveredExes ?? [],
    externalId: base?.externalId ?? null,
    installed: base?.installed ?? true,
    installStatus: base?.installStatus ?? (base?.installed === false ? 'not_installed' : 'installed'),
    source: base?.source ?? null,
    isWindows: windowsGame,
    prefixDisplayPath: prefixSubpath,
    playTime: '0 часов',
    lastPlayed: 'Не запускалась',
    isFavorite: Boolean(base?.isFavorite),
    isolationPath: windowsGame
      ? `~/Storm Launcher/Prefixes/${sanitizeGameId(base?.id ?? gameId.value)}`
      : base?.executablePath || 'Не указан',
    protonVersion: resolvedLayerName,
    protonLayerId: selectedCompatibilityLayer.value?.id ?? configuredLayer ?? '',
    launchParams: rawArgs || 'Отсутствуют',
    rawLaunchArgs: rawArgs ?? '',
    developer: 'Не указан',
    publisher: 'Не указан',
    version: '—',
    size: '—',
    description:
      base?.description?.trim() ||
      (base?.executablePath
        ? `Игра из библиотеки (${base.executablePath}).`
        : base?.installerPath
          ? `Установщик: ${base.installerPath}`
          : 'Информация об игре отсутствует.'),
  }
})

const sourceInfo = computed(() => resolveGameSource(game.value.source))
const isStormManaged = computed(() => sourceInfo.value.isStormManaged)
const isInstalling = computed(() => isGameInstalling(game.value.id))
const isBusy = computed(() => isLaunching.value || isInstalling.value)
const isUninstalled = computed(() => game.value.installStatus === 'not_installed')

function formatPercent(value: number): string {
  const clamped = Math.max(0, Math.min(100, Number.isFinite(value) ? value : 0))
  return `${String(Math.round(clamped)).padStart(2, '0')}%`
}

async function fetchCompatibilityLayers() {
  try {
    compatibilityLayers.value = await invoke<CompatibilityLayer[]>('get_compatibility_layers')
  } catch (err) {
    console.error('Не удалось загрузить список слоёв совместимости:', err)
  } finally {
    layersLoaded.value = true
  }
}

function openGameSettingsDrawer(focusField: GameSettingsFocusField = null) {
  settingsFocusField.value = focusField
  isGameSettingsDrawerOpen.value = true
}

function handleSaveGameSettings(payload: {
  protonVersion: string
  launchParams: string
  executablePath: string
  cover: string | null
}) {
  if (!game.value.id) return
  const normalizedArgs = payload.launchParams === 'Отсутствуют' ? '' : payload.launchParams.trim()
  updateGameSettings(game.value.id, {
    compatibilityLayer: payload.protonVersion,
    launchArgs: normalizedArgs,
    executablePath: payload.executablePath,
    cover: payload.cover,
  })
}

function handleToggleFavorite() {
  if (!game.value.id) return
  toggleFavorite(game.value.id)
}

function findMatchingPendingDownload(targetGame: LibraryGame): DownloadItem | undefined {
  const pending = downloads.value.filter(
    (d) =>
      d.kind === 'compatibility_layer' &&
      (d.status === 'downloading' || d.status === 'paused' || d.status === 'queued')
  )
  if (pending.length === 0) return undefined

  const configured = targetGame.compatibilityLayer?.trim().toLowerCase()
  if (configured) {
    const matched = pending.find(
      (d) =>
        d.id.toLowerCase() === configured ||
        (d.version && d.version.toLowerCase() === configured) ||
        d.title.toLowerCase() === configured ||
        configured.includes(d.version?.toLowerCase() ?? '\0')
    )
    if (matched) return matched
  }

  const selected = selectedCompatibilityLayer.value
  if (selected) {
    const matchedBySelected = pending.find(
      (d) =>
        d.id === selected.id ||
        d.title.toLowerCase() === selected.name.toLowerCase() ||
        (d.version && selected.version && d.version.toLowerCase() === selected.version.toLowerCase())
    )
    if (matchedBySelected) return matchedBySelected
  }

  // Если ни одного реального Proton-слоя не установлено (только системная заглушка),
  // но в очереди уже качается слой совместимости — дожидаемся его.
  const hasRealLayer = compatibilityLayers.value.some((l) => l.path.trim().length > 0)
  if (!hasRealLayer && isWindowsGame(targetGame)) {
    return pending[0]
  }

  return undefined
}

async function invokeLaunchBackend(
  targetGame: LibraryGame,
  layer: CompatibilityLayer | null
) {
  const exeName = getExecutableName(targetGame.executablePath)
  const windowsGame = isWindowsGame(targetGame)
  currentLaunchStep.value = {
    title: windowsGame ? 'Подготовка изолированной среды' : 'Запуск исполняемого файла',
    subtitle: windowsGame
      ? layer?.name ?? 'Proton'
      : exeName || targetGame.title,
    progress: 0,
  }
  nextLaunchStep.value = windowsGame
    ? {
        title: 'Запуск исполняемого файла',
        subtitle: exeName,
        progress: 0,
      }
    : null

  try {
    await invoke('launch_game', {
      game: targetGame,
      compatibilityLayer: layer,
      launchArgs: targetGame.launchArgs?.trim() || null,
    })

    clearLaunchResetTimer()
    launchResetTimer = setTimeout(() => {
      isLaunching.value = false
      nextLaunchStep.value = null
    }, 1000)
  } catch (err) {
    clearLaunchResetTimer()
    isLaunching.value = false
    nextLaunchStep.value = null
    if (!launchError.value) {
      launchError.value = {
        step: currentLaunchStep.value.title,
        message: typeof err === 'string' ? err : err instanceof Error ? err.message : String(err),
      }
    }
  }
}

async function invokeInstallBackend(
  targetGame: LibraryGame,
  layer: CompatibilityLayer | null
) {
  const installerName = getExecutableName(targetGame.installerPath || targetGame.executablePath)
  currentLaunchStep.value = {
    title: 'Подготовка изолированной среды',
    subtitle: layer?.name ?? 'Proton',
    progress: 0,
  }
  nextLaunchStep.value = {
    title: 'Выполнение установщика',
    subtitle: installerName,
    progress: 0,
  }

  try {
    const result = await runGameInstaller(targetGame, layer)
    clearLaunchResetTimer()
    isLaunching.value = false
    nextLaunchStep.value = null

    if (!result.success && result.message && !launchError.value) {
      launchError.value = {
        step: 'Поиск исполняемого файла',
        message: result.message,
      }
    }
  } catch (err) {
    clearLaunchResetTimer()
    isLaunching.value = false
    nextLaunchStep.value = null
    if (!launchError.value) {
      launchError.value = {
        step: currentLaunchStep.value.title,
        message: typeof err === 'string' ? err : err instanceof Error ? err.message : String(err),
      }
    }
  }
}

async function handleInstall() {
  const targetGame = matchedGame.value
  if (!targetGame || isBusy.value) return

  clearLaunchResetTimer()
  launchError.value = null
  isLaunching.value = true

  const pendingDownload = findMatchingPendingDownload(targetGame)
  if (pendingDownload) {
    const installerName = getExecutableName(targetGame.installerPath || targetGame.executablePath)
    waitingDownloadId.value = pendingDownload.id
    waitingDownloadAction.value = 'install'
    currentLaunchStep.value = {
      title: 'Установка слоя совместимости',
      subtitle: pendingDownload.title,
      progress: pendingDownload.progress,
    }
    nextLaunchStep.value = {
      title: 'Выполнение установщика',
      subtitle: installerName,
      progress: 0,
    }
    return
  }

  await invokeInstallBackend(targetGame, selectedCompatibilityLayer.value)
}

async function handlePlay() {
  const targetGame = matchedGame.value
  if (!targetGame || isBusy.value) return

  clearLaunchResetTimer()
  launchError.value = null
  isLaunching.value = true

  const pendingDownload = findMatchingPendingDownload(targetGame)
  if (pendingDownload) {
    const exeName = getExecutableName(targetGame.executablePath)
    const windowsGame = isWindowsGame(targetGame)
    waitingDownloadId.value = pendingDownload.id
    waitingDownloadAction.value = 'launch'
    currentLaunchStep.value = {
      title: 'Установка слоя совместимости',
      subtitle: pendingDownload.title,
      progress: pendingDownload.progress,
    }
    nextLaunchStep.value = windowsGame
      ? {
          title: 'Создание изолированной среды',
          subtitle: `StormLauncher/Prefixes/${sanitizeGameId(targetGame.id)}`,
          progress: 0,
        }
      : {
          title: 'Запуск исполняемого файла',
          subtitle: exeName,
          progress: 0,
        }
    return
  }

  await invokeLaunchBackend(targetGame, selectedCompatibilityLayer.value)
}

watch(
  downloads,
  async (list) => {
    const activeWaitId = waitingDownloadId.value
    if (!activeWaitId || !isLaunching.value) return

    const item = list.find((entry) => entry.id === activeWaitId)
    if (!item) {
      waitingDownloadId.value = null
      isLaunching.value = false
      nextLaunchStep.value = null
      launchError.value = {
        step: 'Установка слоя совместимости',
        message: 'Загрузка слоя совместимости была отменена.',
      }
      return
    }

    if (item.status === 'error') {
      waitingDownloadId.value = null
      isLaunching.value = false
      nextLaunchStep.value = null
      launchError.value = {
        step: 'Установка слоя совместимости',
        message: item.error || 'Не удалось скачать или распаковать слой совместимости.',
      }
      return
    }

    if (item.status === 'completed') {
      waitingDownloadId.value = null
      await fetchCompatibilityLayers()
      const targetGame = matchedGame.value
      if (!targetGame) {
        isLaunching.value = false
        return
      }
      const matchedInstalled =
        compatibilityLayers.value.find(
          (layer) =>
            (item.targetPath && layer.path === item.targetPath) ||
            (item.version && layer.version === item.version) ||
            layer.name === item.title
        ) ?? selectedCompatibilityLayer.value

      if (waitingDownloadAction.value === 'install') {
        await invokeInstallBackend(targetGame, matchedInstalled)
      } else {
        await invokeLaunchBackend(targetGame, matchedInstalled)
      }
      return
    }

    currentLaunchStep.value = {
      title: 'Установка слоя совместимости',
      subtitle: item.title,
      progress: item.progress,
    }
  },
  { deep: true }
)

watch(completedSequence, () => {
  void fetchCompatibilityLayers()
})

function goBackToLibrary() {
  router.push({ name: 'library' })
}

function tryTriggerAutoInstall() {
  if (route.query.autoInstall !== '1' || !layersLoaded.value) return
  const targetGame = matchedGame.value
  if (!targetGame || isBusy.value) return
  if (!targetGame.installerPath) return

  void router.replace({ name: 'game-detail', params: { id: targetGame.id } })
  void handleInstall()
}

watch([matchedGame, layersLoaded, () => route.query.autoInstall], () => {
  tryTriggerAutoInstall()
})

onMounted(async () => {
  if (!games.value.length) {
    void fetchGames()
  }

  try {
    unlistenCallbacks.push(
      await listen<LaunchProgressPayload>('launch-progress', (event) => {
        if (event.payload.gameId !== game.value.id) return
        currentLaunchStep.value = {
          title: event.payload.title,
          subtitle: event.payload.subtitle,
          progress: event.payload.progress,
        }
        nextLaunchStep.value = event.payload.nextStep ?? null
      }),
      await listen<LaunchStartedPayload>('launch-started', (event) => {
        if (event.payload.gameId !== game.value.id) return
        currentLaunchStep.value = {
          title: event.payload.title,
          subtitle: event.payload.subtitle,
          progress: 100,
        }
        nextLaunchStep.value = null
        clearLaunchResetTimer()
        launchResetTimer = setTimeout(() => {
          isLaunching.value = false
        }, 1000)
      }),
      await listen<LaunchErrorPayload>('launch-error', (event) => {
        if (event.payload.gameId !== game.value.id) return
        clearLaunchResetTimer()
        waitingDownloadId.value = null
        isLaunching.value = false
        nextLaunchStep.value = null
        launchError.value = {
          step: event.payload.stepTitle,
          message: event.payload.error,
        }
      })
    )
  } catch {
    // Игнорируем вне среды Tauri
  }

  await fetchCompatibilityLayers()
  tryTriggerAutoInstall()
})

onUnmounted(() => {
  clearLaunchResetTimer()
  for (const unlisten of unlistenCallbacks) {
    unlisten()
  }
})
</script>

<template>
  <div class="game-view">
    <div v-if="isLoading && !matchedGame" class="game-not-found">
      <p>Загрузка данных игры...</p>
    </div>

    <div v-else-if="!matchedGame && games.length > 0" class="game-not-found">
      <p>Игра «{{ gameId }}» не найдена в библиотеке.</p>
      <BaseButton variant="ghost" @click="goBackToLibrary">
        Вернуться в библиотеку
      </BaseButton>
    </div>

    <template v-else>
      <div class="game-hero">
        <div class="game-poster-wrapper">
          <GameCover
            :cover="game.cover"
            :title="game.title"
            aspect-ratio="3 / 4"
          />
        </div>

        <div class="game-hero-content">
          <div class="game-hero-wrap">
            <h1>{{ game.title }}</h1>

            <!-- Блок действий -->
            <div class="game-actions-row">
              <template v-if="!isBusy">
                <BaseButton
                  v-if="isUninstalled"
                  variant="primary"
                  size="lg"
                  icon-name="Download"
                  :disabled="!matchedGame"
                  @click="handleInstall"
                >
                  Установить
                </BaseButton>

                <BaseButton
                  v-else
                  variant="primary"
                  size="lg"
                  icon-name="Play"
                  :disabled="!matchedGame"
                  @click="handlePlay"
                >
                  Играть
                </BaseButton>

                <div class="game-meta-stats">
                  <div class="source-meta-block">
                    <img
                      v-if="sourceInfo.icon"
                      :src="sourceInfo.icon"
                      :alt="sourceInfo.label"
                      class="source-meta-icon"
                    />
                    <div class="source-meta-text">
                      <p class="text-caption stats-item-caption">Источник:</p>
                      <span class="text-body-small stats-item-value">
                        {{ sourceInfo.label }}
                      </span>
                    </div>
                  </div>

                  <span class="separator">|</span>

                  <div class="stats-item">
                    <p class="text-caption stats-item-caption">Время в игре:</p>
                    <p class="text-body-small stats-item-value">{{ game.playTime }}</p>
                  </div>

                  <span class="separator">|</span>

                  <div class="stats-item">
                    <p class="text-caption stats-item-caption">Последний запуск:</p>
                    <p class="text-body-small stats-item-value">{{ game.lastPlayed }}</p>
                  </div>
                </div>
              </template>

              <template v-else>
                <!-- Состояние подготовки к запуску / установки -->
                <div class="launching-status-container">
                  <BaseButton variant="primary" size="lg" disabled>
                    {{ isInstalling ? 'Установка игры' : 'Готовим к запуску' }}
                  </BaseButton>

                  <div class="progress-block">
                    <p class="progress-percent">
                      {{ formatPercent(currentLaunchStep.progress) }}
                    </p>
                    <div class="progress-block-description">
                      <p class="progress-label text-caption">{{ currentLaunchStep.title }}</p>
                      <p class="progress-subtitle">{{ currentLaunchStep.subtitle }}</p>
                    </div>
                  </div>

                  <template v-if="nextLaunchStep">
                    <span class="progress-separator">›</span>
                    <div class="progress-block no-active">
                      <span class="progress-percent">
                        {{ formatPercent(nextLaunchStep.progress) }}
                      </span>
                      <div class="progress-block-description">
                        <span class="progress-label text-caption">{{ nextLaunchStep.title }}</span>
                        <span class="progress-subtitle">{{ nextLaunchStep.subtitle }}</span>
                      </div>
                    </div>
                  </template>
                </div>
              </template>
            </div>

            <div v-if="launchError" class="launch-error-banner" role="alert">
              <div class="launch-error-content">
                <p v-if="launchError.step" class="launch-error-title text-caption">
                  Ошибка на этапе «{{ launchError.step }}»
                </p>
                <p class="launch-error-message text-body-small">{{ launchError.message }}</p>
              </div>
              <button
                type="button"
                class="launch-error-dismiss"
                title="Скрыть ошибку"
                @click="launchError = null"
              >
                ✕
              </button>
            </div>
          </div>

          <!-- Второстепенные действия -->
          <div class="game-sub-actions">
            <button
              type="button"
              class="text-action-btn text-body-medium"
              @click="handleToggleFavorite"
            >
              <img src="@/assets/icons/stylized/Heart-Stylized.svg" alt="Favorites" />
              {{ game.isFavorite ? 'В избранном' : 'Добавить в избранное' }}
            </button>

            <template v-if="isStormManaged">
              <span class="separator">|</span>
              <button
                type="button"
                class="text-action-btn text-body-medium"
                @click="openGameSettingsDrawer(null)"
              >
                <img src="@/assets/icons/stylized/Settings-Stylized.svg" alt="Settings" />
                Настройки игры
              </button>
            </template>
          </div>
        </div>
      </div>

      <!-- Секция: Изолированная среда (только для игр Storm) -->
      <section v-if="isStormManaged" class="game-card-section">
        <div class="section-icon-wrap">
          <img src="@/assets/icons/stylized/Isolated-Environment.svg" alt="Isolated Environment" />
        </div>
        <div class="section-body">
          <h3>Изолированная среда</h3>
          <p class="section-text">Расположение изолированного слоя: {{ game.isolationPath }}</p>
          <p class="section-text">Выбранный слой совместимости: {{ game.protonVersion }}</p>
          <button
            type="button"
            class="link-btn"
            @click="openGameSettingsDrawer('proton')"
          >
            Изменить
          </button>
        </div>
      </section>

      <!-- Секция: Дополнительные параметры запуска (только для игр Storm) -->
      <section v-if="isStormManaged" class="game-card-section">
        <div class="section-icon-wrap">
          <img src="@/assets/icons/stylized/Code-Stylized.svg" alt="Code" />
        </div>
        <div class="section-body">
          <h3>Дополнительные параметры запуска</h3>
          <p class="section-text">{{ game.launchParams }}</p>
          <button
            type="button"
            class="link-btn"
            @click="openGameSettingsDrawer('launch-params')"
          >
            Изменить
          </button>
        </div>
      </section>

      <!-- Секция: Об игре -->
      <section class="game-card-section">
        <div class="section-icon-wrap">
          <img src="@/assets/icons/stylized/Sticker-Stylized.svg" alt="Об игре" />
        </div>
        <div class="section-body">
          <h3>Об игре</h3>
          <div class="about-block">
            <p>Разработчик: <span>{{ game.developer }}</span></p>
            <p>Издатель: <span>{{ game.publisher }}</span></p>
            <p>Установленная версия: <span>{{ game.version }}</span></p>
            <p>Размер: <span>{{ game.size }}</span></p>
          </div>
          <p class="game-description-text">{{ game.description }}</p>
        </div>
      </section>
    </template>

    <!-- Дровер настроек игры -->
    <GameSettingsDrawer
      v-model:open="isGameSettingsDrawerOpen"
      :game-id="game.id"
      :game-title="game.title"
      :proton-version="game.protonLayerId"
      :launch-params="game.launchParams"
      :executable-path="game.executablePath"
      :discovered-exes="game.discoveredExes"
      :cover="game.cover"
      :compatibility-layers="compatibilityLayers"
      :focus-field="settingsFocusField"
      @save="handleSaveGameSettings"
    />
  </div>
</template>

<style scoped>
.game-view {
  display: flex;
  flex-direction: column;
  gap: 16px;
  padding: 0 32px;
  box-sizing: border-box;
  width: 100%;
  margin: 0 auto;
  overflow-y: auto;
}

.game-hero {
  display: flex;
  gap: 32px;
  align-items: center;
  padding-bottom: 8px;
}

.game-poster-wrapper {
  width: 210px;
  flex-shrink: 0;
}

.game-hero-content {
  display: flex;
  flex-direction: column;
  gap: 36px;
  flex: 1;
}

.game-hero-wrap {
  display: flex;
  flex-direction: column;
  gap: 20px;
}

.game-actions-row {
  display: flex;
  align-items: center;
  gap: 32px;
  flex-wrap: wrap;
}

.game-meta-stats {
  display: flex;
  align-items: center;
  gap: 24px;
}

.stats-item {
  display: flex;
  flex-direction: column;
  gap: 4px;
}

.stats-item-caption {
  color: var(--color-text-secondary);
}

.separator {
  color: var(--color-border-primary);
}

.game-sub-actions {
  display: flex;
  align-items: center;
  gap: 24px;
}

.text-action-btn {
  background: transparent;
  border: none;
  color: var(--color-text-default);
  cursor: pointer;
  display: flex;
  align-items: center;
  gap: 8px;
  padding: 0;
  transition: color 0.2s ease;
}

.text-action-btn:hover {
  color: var(--color-text-primary);
}

/* Карточки-секции */
.game-card-section {
  display: flex;
  gap: 20px;
  background-color: var(--color-surface-soft);
  border-radius: var(--radius-default, 8px);
  padding: 24px;
  box-sizing: border-box;
  align-items: start;
}

.section-icon-wrap {
  display: flex;
  align-items: center;
  justify-content: center;
  flex-shrink: 0;
}

.section-body {
  display: flex;
  flex-direction: column;
  gap: 6px;
  flex: 1;
}

.section-text {
  color: var(--color-text-default);
  margin: 0;
}

.link-btn {
  background: transparent;
  border: none;
  color: var(--color-text-primary);
  font-size: var(--font-size-body-medium);
  cursor: pointer;
  padding: 4px 0 0 0;
  text-align: left;
  width: fit-content;
}

.about-block {
  display: flex;
  flex-direction: column;
  gap: 12px;
}

.about-block p {
  color: var(--color-text-default);
  margin: 0;
}

.about-block span {
  color: var(--color-text-default);
}

.game-description-text {
  color: var(--color-text-default);
  margin: 8px 0 0 0;
  line-height: 1.6;
}

/* Состояние загрузки / подготовки к запуску */
.launching-status-container {
  display: flex;
  align-items: center;
  gap: 32px;
  flex-wrap: wrap;
}

.progress-block {
  display: flex;
  flex-direction: row;
  align-items: center;
  gap: 12px;
}

.progress-percent {
  color: var(--color-text-default);
  font-weight: 400;
  font-size: 38px;
  line-height: 38px;
  letter-spacing: 1px;
  font-variant-numeric: tabular-nums;
}

.progress-block-description {
  display: flex;
  flex-direction: column;
  gap: 2px;
}

.progress-label {
  color: var(--color-text-secondary);
}

.progress-subtitle {
  color: var(--color-text-default);
  font-size: var(--font-size-body-small);
  line-height: var(--line-height-body-small);
}

.progress-separator {
  color: var(--color-text-secondary);
  font-size: 22px;
  line-height: 1;
}

.no-active {
  opacity: 0.32;
}

.launch-error-banner {
  display: flex;
  align-items: flex-start;
  justify-content: space-between;
  gap: 12px;
  padding: 12px 16px;
  border-radius: var(--radius-default);
  background: rgba(239, 68, 68, 0.14);
  border: 1px solid rgba(239, 68, 68, 0.4);
  color: #fecaca;
}

.launch-error-content {
  display: flex;
  flex-direction: column;
  gap: 4px;
}

.launch-error-title {
  color: #fca5a5;
  font-weight: 500;
}

.launch-error-message {
  color: #fecaca;
  word-break: break-word;
  white-space: pre-line;
  margin: 0;
}

.launch-error-dismiss {
  background: transparent;
  border: none;
  color: #fca5a5;
  cursor: pointer;
  padding: 2px 4px;
  font-size: 14px;
  line-height: 1;
}

.launch-error-dismiss:hover {
  color: #ffffff;
}

.source-meta-block {
  display: flex;
  align-items: center;
  gap: 12px;
}

.source-meta-icon {
  width: 32px;
  height: 32px;
  flex-shrink: 0;
}

.source-meta-text {
  display: flex;
  flex-direction: column;
  gap: 4px;
}
</style>
