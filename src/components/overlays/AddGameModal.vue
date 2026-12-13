<script setup lang="ts">
import { computed, nextTick, onUnmounted, ref, watch } from 'vue'
import { useRouter } from 'vue-router'
import { invoke } from '@tauri-apps/api/core'
import { getCurrentWebview } from '@tauri-apps/api/webview'
import type { UnlistenFn } from '@tauri-apps/api/event'
import BaseModal from '@/components/ui/BaseModal.vue'
import BaseSegments from '@/components/ui/BaseSegments.vue'
import BaseInput from '@/components/ui/BaseInput.vue'
import BaseSelect from '@/components/ui/BaseSelect.vue'
import BaseTextArea from '@/components/ui/BaseTextArea.vue'
import BaseButton from '@/components/ui/BaseButton.vue'
import { useGames } from '@/composables/useGames'
import type { CompatibilityLayer } from '@/types/compatibility'
import type { AddGameMode, GamePlatform } from '@/types/library'

const props = defineProps<{ isOpen: boolean }>()
const emit = defineEmits<{ (e: 'close'): void }>()

const router = useRouter()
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
  'installer',
])

const modeSegments: Array<{ label: string; value: AddGameMode }> = [
  { label: 'Установщик', value: 'installer' },
  { label: 'Распакованная игра', value: 'unpacked' },
]

const platformOptions: Array<{ label: string; value: GamePlatform }> = [
  { label: 'Windows', value: 'windows' },
  { label: 'Linux', value: 'linux' },
]

const addMode = ref<AddGameMode>('installer')
const gamePath = ref('')
const gameName = ref('')
const gameDescription = ref('')
const selectedPlatform = ref<GamePlatform>('windows')
const selectedProton = ref('')
const coverPath = ref<string | null>(null)
const validationError = ref<string | null>(null)

const protonOptions = ref<Array<{ label: string; value: string }>>([])
const isPickingFile = ref(false)
const isDraggingOver = ref(false)
const platformManuallyChanged = ref(false)
const modeManuallyChanged = ref(false)

const fallbackGameInputRef = ref<HTMLInputElement | null>(null)
let unlistenDragDrop: UnlistenFn | null = null

const pathFieldLabel = computed(() =>
  addMode.value === 'installer' ? 'Путь к установщику' : 'Путь к игре'
)

function detectPlatformFromPath(filePath: string): GamePlatform {
  const lower = filePath.trim().toLowerCase()
  return WINDOWS_EXTENSIONS.some((ext) => lower.endsWith(ext)) ? 'windows' : 'linux'
}

function detectAddModeFromPath(filePath: string): AddGameMode {
  const segments = filePath.trim().split(/[/\\]/).filter(Boolean)
  const fileName = (segments[segments.length - 1] ?? '').toLowerCase()
  if (!fileName) return addMode.value

  if (
    fileName.endsWith('.msi') ||
    ((fileName.startsWith('setup') || fileName.startsWith('install')) &&
      (fileName.endsWith('.exe') || fileName.endsWith('.bat')))
  ) {
    return 'installer'
  }

  return 'unpacked'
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
    const parentSegment =
      segments.length >= 2 ? cleanSegment(segments[segments.length - 2] ?? '') : ''
    if (parentSegment) {
      return parentSegment
    }
  }

  return cleanedStem || cleanSegment(fileName) || fileName
}

function resetForm() {
  addMode.value = 'installer'
  gamePath.value = ''
  gameName.value = ''
  gameDescription.value = ''
  selectedPlatform.value = 'windows'
  coverPath.value = null
  validationError.value = null
  isDraggingOver.value = false
  platformManuallyChanged.value = false
  modeManuallyChanged.value = false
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
  platformManuallyChanged.value = false
  modeManuallyChanged.value = false

  addMode.value = detectAddModeFromPath(filePath)
  selectedPlatform.value = detectPlatformFromPath(filePath)
  gamePath.value = filePath
  gameName.value = deriveTitleFromPath(filePath)

  if (addMode.value === 'unpacked') {
    try {
      const localCover = await invoke<string | null>('find_local_cover', { gamePath: filePath })
      coverPath.value = localCover ?? null
    } catch {
      coverPath.value = null
    }
  } else {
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

function handleDomDragOver(event: DragEvent) {
  event.preventDefault()
  isDraggingOver.value = true
}

function handleDomDragLeave(event: DragEvent) {
  const currentTarget = event.currentTarget as HTMLElement | null
  const related = event.relatedTarget as Node | null
  if (currentTarget && related && currentTarget.contains(related)) return
  isDraggingOver.value = false
}

function handleDomDrop(event: DragEvent) {
  event.preventDefault()
  isDraggingOver.value = false
  const file = event.dataTransfer?.files?.[0] as (File & { path?: string }) | undefined
  if (!file) return

  const resolvedPath = file.path?.trim() || file.name
  if (resolvedPath) {
    void applySelectedGameFile(resolvedPath)
  }
}

async function attachTauriDragDrop() {
  detachTauriDragDrop()
  try {
    unlistenDragDrop = await getCurrentWebview().onDragDropEvent((event) => {
      if (!props.isOpen) return
      if (event.payload.type === 'enter' || event.payload.type === 'over') {
        isDraggingOver.value = true
      } else if (event.payload.type === 'leave') {
        isDraggingOver.value = false
      } else if (event.payload.type === 'drop') {
        isDraggingOver.value = false
        const droppedPath = event.payload.paths[0]
        if (droppedPath) {
          void applySelectedGameFile(droppedPath)
        }
      }
    })
  } catch {
    // Игнорируем вне среды Tauri
  }
}

function detachTauriDragDrop() {
  if (unlistenDragDrop) {
    unlistenDragDrop()
    unlistenDragDrop = null
  }
}

function handleModeChange(value: string | number) {
  if (value === 'installer' || value === 'unpacked') {
    addMode.value = value
    modeManuallyChanged.value = true
  }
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
    validationError.value =
      addMode.value === 'installer'
        ? 'Укажите путь к установщику и название игры'
        : 'Укажите путь к игре и название игры'
    return
  }

  const mode = addMode.value
  const created = addCustomGame({
    mode,
    title: trimmedTitle,
    executablePath: mode === 'unpacked' ? trimmedPath : undefined,
    installerPath: mode === 'installer' ? trimmedPath : undefined,
    platform: selectedPlatform.value,
    compatibilityLayer: selectedPlatform.value === 'windows' ? selectedProton.value : undefined,
    description: gameDescription.value,
    cover: mode === 'unpacked' ? coverPath.value : null,
    isFavorite: false,
  })

  resetForm()
  emit('close')

  if (mode === 'installer') {
    void router.push({
      name: 'game-detail',
      params: { id: created.id },
      query: { autoInstall: '1' },
    })
  }
}

watch(gamePath, (newPath) => {
  const trimmed = newPath.trim()
  if (validationError.value && trimmed && gameName.value.trim()) {
    validationError.value = null
  }
  if (!platformManuallyChanged.value && trimmed) {
    selectedPlatform.value = detectPlatformFromPath(trimmed)
  }
  if (!modeManuallyChanged.value && trimmed) {
    addMode.value = detectAddModeFromPath(trimmed)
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
    if (!open) {
      detachTauriDragDrop()
      isDraggingOver.value = false
      return
    }

    resetForm()
    void loadCompatibilityLayers()
    void attachTauriDragDrop()
    await nextTick()
    await openGameFilePicker(false)
  }
)

onUnmounted(() => {
  detachTauriDragDrop()
})
</script>

<template>
  <BaseModal
    :is-open="isOpen"
    title="Добавление игры"
    @close="emit('close')"
  >
    <form
      id="add-game-form"
      class="add-game-form"
      :class="{ 'is-dragging': isDraggingOver }"
      @dragover="handleDomDragOver"
      @dragleave="handleDomDragLeave"
      @drop="handleDomDrop"
      @submit.prevent="handleAddGame"
    >
      <BaseSegments
        :model-value="addMode"
        :items="modeSegments"
        @update:model-value="handleModeChange"
      />

      <BaseInput
        v-model="gamePath"
        :label="pathFieldLabel"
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

      <BaseTextArea
        v-model="gameDescription"
        label="Описание игры (необязательно)"
        placeholder="Описание игры (необязательно)"
      />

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
  gap: 16px;
  flex: 1 0 auto;
  min-height: 0;
  border-radius: var(--radius-default);
  transition: outline-color 0.15s ease, background-color 0.15s ease;
}

.add-game-form.is-dragging {
  outline: 1px dashed var(--color-border-primary);
  outline-offset: 8px;
  background-color: var(--color-surface-soft);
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
