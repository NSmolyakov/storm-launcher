<script setup lang="ts">
import { nextTick, ref, watch } from 'vue'
import { invoke } from '@tauri-apps/api/core'
import BaseModal from '@/components/ui/BaseModal.vue'
import BaseInput from '@/components/ui/BaseInput.vue'
import BaseSelect from '@/components/ui/BaseSelect.vue'
import BaseTextArea from '@/components/ui/BaseTextArea.vue'
import BaseCheckbox from '@/components/ui/BaseCheckbox.vue'
import BaseButton from '@/components/ui/BaseButton.vue'
import GameCover from '@/components/ui/GameCover.vue'
import { useGames } from '@/composables/useGames'
import type { CompatibilityLayer } from '@/types/compatibility'
import type { GamePlatform } from '@/types/library'

const props = defineProps<{ isOpen: boolean }>()
const emit = defineEmits<{ (e: 'close'): void }>()

const { addCustomGame } = useGames()

const WINDOWS_EXTENSIONS = ['.exe', '.msi', '.bat']
const GENERIC_EXECUTABLE_NAMES = new Set([
  'game',
  'launcher',
  'start',
  'play',
  'run',
  'main',
  'app',
  'setup',
  'install',
])

const platformOptions: Array<{ label: string; value: GamePlatform }> = [
  { label: 'Windows', value: 'windows' },
  { label: 'Linux', value: 'linux' },
]

const gamePath = ref('')
const gameName = ref('')
const gameDescription = ref('')
const selectedPlatform = ref<GamePlatform>('windows')
const selectedProton = ref('')
const coverPath = ref<string | null>(null)
const isFavorite = ref(true)
const validationError = ref<string | null>(null)

const protonOptions = ref<Array<{ label: string; value: string }>>([])
const isPickingFile = ref(false)
const platformManuallyChanged = ref(false)

const fallbackGameInputRef = ref<HTMLInputElement | null>(null)
const fallbackCoverInputRef = ref<HTMLInputElement | null>(null)

function detectPlatformFromPath(filePath: string): GamePlatform {
  const lower = filePath.trim().toLowerCase()
  return WINDOWS_EXTENSIONS.some((ext) => lower.endsWith(ext)) ? 'windows' : 'linux'
}

function cleanSegment(raw: string): string {
  return raw.replace(/[-_]+/g, ' ').replace(/\s+/g, ' ').trim()
}

function deriveTitleFromPath(filePath: string): string {
  const segments = filePath.split(/[/\\]/).filter(Boolean)
  const fileName = segments[segments.length - 1] ?? ''
  if (!fileName) return ''

  const dotIndex = fileName.lastIndexOf('.')
  const rawStem = dotIndex > 0 ? fileName.slice(0, dotIndex) : fileName
  const cleanedStem = cleanSegment(rawStem)

  if (!cleanedStem || GENERIC_EXECUTABLE_NAMES.has(cleanedStem.toLowerCase())) {
    const parentSegment = segments.length >= 2 ? cleanSegment(segments[segments.length - 2] ?? '') : ''
    if (parentSegment) {
      return parentSegment
    }
  }

  return cleanedStem || cleanSegment(fileName) || fileName
}

function resetForm() {
  gamePath.value = ''
  gameName.value = ''
  gameDescription.value = ''
  selectedPlatform.value = 'windows'
  coverPath.value = null
  isFavorite.value = true
  validationError.value = null
  platformManuallyChanged.value = false
}

async function loadCompatibilityLayers() {
  try {
    const layers = await invoke<CompatibilityLayer[]>('get_compatibility_layers')
    protonOptions.value = layers.map((layer) => ({
      label: layer.name,
      value: layer.id,
    }))

    const defaultLayer = layers.find((layer) => layer.isDefault) ?? layers[0]
    if (defaultLayer && !protonOptions.value.some((opt) => opt.value === selectedProton.value)) {
      selectedProton.value = defaultLayer.id
    }
  } catch {
    if (protonOptions.value.length === 0) {
      protonOptions.value = [
        { label: 'Proton (Системный по умолчанию)', value: 'system-default-proton' },
      ]
      selectedProton.value = 'system-default-proton'
    }
  }
}

async function applySelectedGameFile(filePath: string) {
  validationError.value = null
  gamePath.value = filePath
  platformManuallyChanged.value = false
  selectedPlatform.value = detectPlatformFromPath(filePath)
  gameName.value = deriveTitleFromPath(filePath)

  try {
    const localCover = await invoke<string | null>('find_local_cover', { gamePath: filePath })
    coverPath.value = localCover ?? null
  } catch {
    coverPath.value = null
  }
}

async function openGameFilePicker(allowBrowserFallback = false) {
  if (isPickingFile.value) return
  isPickingFile.value = true

  try {
    const selected = await invoke<string | null>('pick_game_file')
    if (!props.isOpen) return
    if (selected) {
      await applySelectedGameFile(selected)
    }
  } catch {
    if (allowBrowserFallback && props.isOpen) {
      fallbackGameInputRef.value?.click()
    }
  } finally {
    isPickingFile.value = false
  }
}

async function openCoverImagePicker() {
  if (isPickingFile.value) return
  isPickingFile.value = true

  try {
    const selected = await invoke<string | null>('pick_cover_image')
    if (!props.isOpen) return
    if (selected) {
      coverPath.value = selected
    }
  } catch {
    if (props.isOpen) {
      fallbackCoverInputRef.value?.click()
    }
  } finally {
    isPickingFile.value = false
  }
}

function handleFallbackGameFileChange(event: Event) {
  const input = event.target as HTMLInputElement
  const file = input.files?.[0] as (File & { path?: string }) | undefined
  input.value = ''
  if (!file) return

  const resolvedPath = file.path?.trim() || file.name
  if (resolvedPath) {
    void applySelectedGameFile(resolvedPath)
  }
}

function handleFallbackCoverChange(event: Event) {
  const input = event.target as HTMLInputElement
  const file = input.files?.[0]
  input.value = ''
  if (!file) return

  const reader = new FileReader()
  reader.onload = () => {
    if (typeof reader.result === 'string' && props.isOpen) {
      coverPath.value = reader.result
    }
  }
  reader.readAsDataURL(file)
}

function handlePlatformUpdate(value: string | number) {
  if (value === 'windows' || value === 'linux') {
    selectedPlatform.value = value
    platformManuallyChanged.value = true
  }
}

function handleProtonUpdate(value: string | number) {
  selectedProton.value = String(value)
}

function handleAddGame() {
  const trimmedPath = gamePath.value.trim()
  const trimmedTitle = gameName.value.trim()

  if (!trimmedPath || !trimmedTitle) {
    validationError.value = 'Укажите путь к игре и название игры'
    return
  }

  addCustomGame({
    title: trimmedTitle,
    executablePath: trimmedPath,
    platform: selectedPlatform.value,
    compatibilityLayer: selectedPlatform.value === 'windows' ? selectedProton.value : undefined,
    description: gameDescription.value,
    cover: coverPath.value,
    isFavorite: isFavorite.value,
  })

  resetForm()
  emit('close')
}

watch(gamePath, (newPath) => {
  if (validationError.value && newPath.trim() && gameName.value.trim()) {
    validationError.value = null
  }
  if (!platformManuallyChanged.value && newPath.trim()) {
    selectedPlatform.value = detectPlatformFromPath(newPath)
  }
})

watch(gameName, (newTitle) => {
  if (validationError.value && newTitle.trim() && gamePath.value.trim()) {
    validationError.value = null
  }
})

watch(
  () => props.isOpen,
  async (open) => {
    if (!open) return

    resetForm()
    void loadCompatibilityLayers()
    await nextTick()
    await openGameFilePicker(false)
  }
)
</script>

<template>
  <BaseModal
    :is-open="isOpen"
    title="Добавление игры"
    @close="emit('close')"
  >
    <form id="add-game-form" class="add-game-form" @submit.prevent="handleAddGame">
      <div class="add-game-top">
        <div class="add-game-fields">
          <BaseInput
            v-model="gamePath"
            label="Путь к игре"
            placeholder="home/admin/..."
            @icon-click="openGameFilePicker(true)"
          >
            <template #icon>
              <svg
                width="20"
                height="20"
                viewBox="0 0 24 24"
                fill="none"
                xmlns="http://www.w3.org/2000/svg"
                aria-hidden="true"
              >
                <path
                  d="M3 7C3 5.89543 3.89543 5 5 5H9.58579C9.851 5 10.1054 5.10536 10.2929 5.29289L12 7H19C20.1046 7 21 7.89543 21 9V17C21 18.1046 20.1046 19 19 19H5C3.89543 19 3 18.1046 3 17V7Z"
                  stroke="currentColor"
                  stroke-width="1.5"
                  stroke-linejoin="round"
                />
              </svg>
            </template>
          </BaseInput>

          <BaseSelect
            :model-value="selectedPlatform"
            label="Платформа исходника"
            :options="platformOptions"
            @update:model-value="handlePlatformUpdate"
          />

          <BaseSelect
            v-if="selectedPlatform === 'windows'"
            :model-value="selectedProton"
            label="Слой совместимости"
            :options="protonOptions"
            @update:model-value="handleProtonUpdate"
          />

          <BaseInput
            v-model="gameName"
            label="Название игры"
            placeholder="Название игры"
          />
        </div>

        <div class="add-game-cover-column">
          <button
            v-if="coverPath"
            type="button"
            class="cover-preview-trigger"
            title="Выбрать обложку"
            @click="openCoverImagePicker"
          >
            <GameCover
              :cover="coverPath"
              :title="gameName || 'Обложка игры'"
              aspect-ratio="3 / 4"
            />
          </button>

          <button
            v-else
            type="button"
            class="cover-empty-frame"
            title="Выбрать обложку"
            @click="openCoverImagePicker"
          >
            <span class="cover-empty-text">
              Мы поищем обложку игры после ввода названия
            </span>
          </button>

          <button
            v-if="coverPath"
            type="button"
            class="change-cover-btn"
            @click="openCoverImagePicker"
          >
            <img src="@/assets/icons/stylized/Edit-Stylized.svg" alt="" />
            <span>Изменить обложку</span>
          </button>
        </div>
      </div>

      <BaseTextArea
        v-model="gameDescription"
        label="Описание игры (необязательно)"
        placeholder="Описание игры (необязательно)"
      />

      <BaseCheckbox v-model="isFavorite" label="Добавить в избранное" />

      <p v-if="validationError" class="validation-error">
        {{ validationError }}
      </p>
    </form>

    <input
      ref="fallbackGameInputRef"
      type="file"
      class="sr-only-input"
      @change="handleFallbackGameFileChange"
    />
    <input
      ref="fallbackCoverInputRef"
      type="file"
      accept=".png,.jpg,.jpeg,.webp,image/png,image/jpeg,image/webp"
      class="sr-only-input"
      @change="handleFallbackCoverChange"
    />

    <template #footer>
      <BaseButton
        form="add-game-form"
        type="submit"
        variant="primary"
        size="lg"
        icon-name="Plus"
        block
      >
        Добавить игру в библиотеку
      </BaseButton>
    </template>
  </BaseModal>
</template>

<style scoped>
.add-game-form {
  display: flex;
  flex-direction: column;
  gap: 20px;
  flex: 1 0 auto;
  min-height: 0;
}

.add-game-top {
  display: grid;
  grid-template-columns: minmax(0, 1fr) 200px;
  gap: 24px;
  align-items: start;
}

.add-game-fields {
  display: flex;
  flex-direction: column;
  gap: 16px;
  min-width: 0;
}

.add-game-cover-column {
  display: flex;
  flex-direction: column;
  align-items: center;
  gap: 12px;
  width: 100%;
}

.cover-preview-trigger,
.cover-empty-frame {
  width: 100%;
  aspect-ratio: 3 / 4;
  border-radius: var(--radius-default);
  padding: 0;
  cursor: pointer;
  overflow: hidden;
  transition: border-color 0.2s ease, background-color 0.2s ease;
}

.cover-preview-trigger {
  border: none;
  background: transparent;
  display: block;
}

.cover-empty-frame {
  display: flex;
  align-items: center;
  justify-content: center;
  padding: 20px;
  background-color: var(--color-surface-medium);
  border: 1px solid var(--color-border-secondary);
  text-align: center;
}

.cover-empty-frame:hover {
  border-color: var(--color-border-default);
  background-color: var(--color-surface-soft);
}

.cover-empty-text {
  font-size: var(--font-size-caption);
  line-height: var(--line-height-caption);
  color: var(--color-text-default);
}

.change-cover-btn {
  display: inline-flex;
  align-items: center;
  justify-content: center;
  gap: 8px;
  background: transparent;
  border: none;
  padding: 4px;
  color: var(--color-text-default);
  font-family: inherit;
  font-size: var(--font-size-body-small);
  line-height: var(--line-height-body-small);
  cursor: pointer;
  transition: opacity 0.15s ease;
}

.change-cover-btn:hover {
  opacity: 0.8;
}

.change-cover-btn img {
  width: 18px;
  height: 18px;
  display: block;
}

.validation-error {
  margin: 0;
  font-size: var(--font-size-body-small);
  line-height: var(--line-height-body-small);
  color: #f87171;
}

.sr-only-input {
  display: none;
}
</style>
