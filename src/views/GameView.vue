<script setup lang="ts">
import { computed, onMounted, ref, watch } from 'vue'
import { useRoute, useRouter } from 'vue-router'
import { invoke } from '@tauri-apps/api/core'
import { useGames } from '../composables/useGames'
import { resolveGameSource } from '@/utils/gameSource'
import BaseButton from '@/components/ui/BaseButton.vue'
import GameCover from '@/components/ui/GameCover.vue'
import GameSettingsDrawer, {
  type GameSettingsFocusField,
} from '@/components/overlays/GameSettingsDrawer.vue'

const route = useRoute()
const router = useRouter()
const { games, isLoading, fetchGames, getGameById,toggleFavorite } = useGames()

// Состояние запуска игры
const isLaunching = ref(false)
const launchError = ref<string | null>(null)

// Состояние дровера настроек игры и целевого поля фокуса
const isGameSettingsDrawerOpen = ref(false)
const settingsFocusField = ref<GameSettingsFocusField>(null)

// Временное локальное состояние настроек для текущей игры до подключения хранения на бэкенде
const customProtonVersion = ref<string | null>(null)
const customLaunchParams = ref<string | null>(null)

const gameId = computed(() => {
  const param = route.params.id
  if (Array.isArray(param)) return param[0] ?? ''
  return typeof param === 'string' ? param : ''
})


// Сбрасываем локальные настройки и ошибки запуска при переходе на другую игру
watch(gameId, () => {
  customProtonVersion.value = null
  customLaunchParams.value = null
  launchError.value = null
})

// Ищем исходную игру в общем состоянии по ID из URL
const matchedGame = computed(() => {
  if (!gameId.value) return undefined
  return getGameById(gameId.value)
})

// Объединяем реальные данные из бэкенда с временными метаданными
const game = computed(() => {
  const base = matchedGame.value

  return {
    id: base?.id ?? gameId.value,
    title: base?.title ?? 'Неизвестная игра',
    cover: base?.cover ?? null,
    executablePath: base?.executablePath ?? '',
    externalId: base?.externalId ?? null,
    installed: base?.installed ?? true,
    source: base?.source ?? null,

    // Временные / дефолтные поля до расширения модели в Rust
    playTime: '0 часов',
    lastPlayed: 'Не запускалась',
    isFavorite: Boolean(base?.isFavorite),
    isolationPath: base?.executablePath || 'Не указан',
    protonVersion: customProtonVersion.value ?? base?.compatibilityLayer ?? 'Proton Cachy OS latest',
    launchParams: customLaunchParams.value ?? 'Отсутствуют',
    developer: 'Не указан',
    publisher: 'Не указан',
    version: '—',
    size: '—',
    description:
        base?.description?.trim() ||
        (base ? `Игра из библиотеки (${base.executablePath}).` : 'Информация об игре отсутствует.'),
  }
})

const sourceInfo = computed(() => resolveGameSource(game.value.source))
const isStormManaged = computed(() => sourceInfo.value.isStormManaged)

function openGameSettingsDrawer(focusField: GameSettingsFocusField = null) {
  settingsFocusField.value = focusField
  isGameSettingsDrawerOpen.value = true
}

function handleSaveGameSettings(payload: {
  protonVersion: string
  launchParams: string
}) {
  customProtonVersion.value = payload.protonVersion
  customLaunchParams.value = payload.launchParams
}

function handleToggleFavorite() {
  if (!game.value.id) return
  toggleFavorite(game.value.id)
}

async function handlePlay() {
  const targetGame = matchedGame.value
  if (!targetGame || isLaunching.value) return

  launchError.value = null
  isLaunching.value = true

  try {
    await invoke('launch_game', { game: targetGame })
  } catch (err) {
    console.error('Не удалось запустить игру:', err)
    launchError.value = typeof err === 'string' ? err : 'Ошибка запуска игры'
  } finally {
    setTimeout(() => {
      isLaunching.value = false
    }, 1200)
  }
}

function goBackToLibrary() {
  router.push({ name: 'library' })
}

onMounted(() => {
  if (!games.value.length) {
    fetchGames()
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
              <template v-if="!isLaunching">
                <BaseButton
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
                <!-- Состояние подготовки -->
                <div class="launching-status-container">
                  <BaseButton variant="primary" size="lg" disabled>
                    Готовим к запуску
                  </BaseButton>
                  <div class="progress-block">
                    <p class="progress-percent">88%</p>
                    <div class="progress-block-description">
                      <p class="progress-label text-caption">Установка слоя совместимости</p>
                      <p>{{ game.protonVersion }}</p>
                    </div>
                  </div>
                  <span class="progress-separator">›</span>
                  <div class="progress-block no-active">
                    <span class="progress-percent">00%</span>
                    <span class="progress-label">
                      Создание изолированной среды<br>{{ game.isolationPath }}
                    </span>
                  </div>
                </div>
              </template>
            </div>

            <p v-if="launchError" class="launch-error">
              {{ launchError }}
            </p>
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
        :proton-version="game.protonVersion"
        :launch-params="game.launchParams"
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

.game-poster-placeholder span {
  color: var(--color-text-default);
  font-weight: 700;
  font-size: 14px;
  text-align: center;
  padding: 0 12px;
}

.game-hero-content {
  display: flex;
  flex-direction: column;
  gap: 36px;
  flex: 1;
}

.game-hero-wrap{
  display: flex;
  flex-direction: column;
  gap:20px;
}

.game-actions-row {
  display: flex;
  align-items: center;
  gap: 32px;
}

.game-meta-stats {
  display: flex;
  align-items: center;
  gap: 32px;
}

.stats-item {
  display: flex;
  flex-direction: column;
  gap: 4px;
}

.stats-item-caption{
  color: var(--color-text-secondary);
}

.game-meta-stats strong {
  color: var(--color-text-default);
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
  gap: 36px;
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
}

.progress-block-description{
  display: flex;
  flex-direction: column;
}

.progress-separator {
  color: var(--color-text-secondary);
}

.no-active{
  opacity: 32%;
}

.game-meta-stats {
  display: flex;
  align-items: center;
  gap: 24px;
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