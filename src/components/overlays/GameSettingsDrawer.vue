<script setup lang="ts">
import { computed, nextTick, ref, watch } from 'vue'
import { invoke } from '@tauri-apps/api/core'
import BaseDrawer from '@/components/ui/BaseDrawer.vue'
import BaseSelect from '@/components/ui/BaseSelect.vue'
import BaseInput from '@/components/ui/BaseInput.vue'
import BaseButton from '@/components/ui/BaseButton.vue'
import GameCover from '@/components/ui/GameCover.vue'
import type { CompatibilityLayer } from '@/types/compatibility'
import type { DropdownOption } from '@/types/dropdown'

export type GameSettingsFocusField = 'proton' | 'launch-params' | 'executable' | null

const BROWSE_EXE_OPTION = '__browse_exe__'

const props = withDefaults(
  defineProps<{
    open: boolean
    gameId?: string
    gameTitle?: string
    protonVersion?: string
    launchArgs?: string
    executablePath?: string
    discoveredExes?: string[]
    cover?: string | null
    compatibilityLayers?: CompatibilityLayer[]
    focusField?: GameSettingsFocusField
  }>(),
  {
    gameId: '',
    gameTitle: '',
    protonVersion: '',
    launchArgs: '',
    executablePath: '',
    discoveredExes: () => [],
    cover: null,
    compatibilityLayers: () => [],
    focusField: null,
  }
)

const emit = defineEmits<{
  (e: 'update:open', value: boolean): void
  (e: 'open-logs'): void
  (
    e: 'save',
    payload: {
      protonVersion: string
      launchArgs: string
      executablePath: string
      cover: string | null
    }
  ): void
}>()

const protonOptions = computed<DropdownOption[]>(() => {
  const options: DropdownOption[] = props.compatibilityLayers.map((layer) => ({
    label: layer.isDefault ? `${layer.name} (По умолчанию)` : layer.name,
    value: layer.id,
  }))

  const current = props.protonVersion.trim()
  if (current && !options.some((opt) => opt.value === current)) {
    options.unshift({ label: current, value: current })
  }

  return options
})

const draftProton = ref('')
const draftLaunchArgs = ref('')
const draftExecutablePath = ref('')
const draftCover = ref<string | null>(null)
const customPickedExes = ref<string[]>([])
const isPickingFile = ref(false)
const hasEntered = ref(false)

const protonSelectRef = ref<{ focus?: () => void } | null>(null)
const launchArgsInputRef = ref<{ focus?: () => void } | null>(null)
const executableSelectRef = ref<{ focus?: () => void } | null>(null)
const fallbackExeInputRef = ref<HTMLInputElement | null>(null)
const fallbackCoverInputRef = ref<HTMLInputElement | null>(null)

const normalizedInitialArgs = computed(() => props.launchArgs.trim())

const defaultLayerId = computed(() => {
  const defaultLayer = props.compatibilityLayers.find((layer) => layer.isDefault)
  return defaultLayer?.id ?? props.compatibilityLayers[0]?.id ?? ''
})

const initialLayerId = computed(() => props.protonVersion || defaultLayerId.value)

function formatExeOptionLabel(exePath: string, allPaths: string[]): string {
  const segments = exePath.split(/[/\\]/).filter(Boolean)
  const baseName = segments[segments.length - 1] ?? exePath
  const hasDuplicateBase = allPaths.some((other) => {
    if (other === exePath) return false
    const otherSegs = other.split(/[/\\]/).filter(Boolean)
    return (otherSegs[otherSegs.length - 1] ?? other) === baseName
  })

  if (!hasDuplicateBase) {
    return baseName
  }

  const driveCIndex = segments.findIndex((seg) => seg.toLowerCase() === 'drive_c')
  if (driveCIndex !== -1 && driveCIndex + 1 < segments.length) {
    return segments.slice(driveCIndex + 1).join('/')
  }

  return segments.slice(-3).join('/')
}

const exeOptions = computed<DropdownOption[]>(() => {
  const uniquePaths: string[] = []
  const seen = new Set<string>()

  const pushPath = (raw?: string) => {
    const trimmed = raw?.trim()
    if (!trimmed || seen.has(trimmed)) return
    seen.add(trimmed)
    uniquePaths.push(trimmed)
  }

  pushPath(props.executablePath)
  pushPath(draftExecutablePath.value)
  for (const item of props.discoveredExes) {
    pushPath(item)
  }
  for (const item of customPickedExes.value) {
    pushPath(item)
  }

  const options: DropdownOption[] = uniquePaths.map((exePath) => ({
    label: formatExeOptionLabel(exePath, uniquePaths),
    value: exePath,
  }))

  options.push({
    label: 'Выбрать другой файл...',
    value: BROWSE_EXE_OPTION,
  })

  return options
})

const isDirty = computed(() => {
  return (
    draftProton.value !== initialLayerId.value ||
    draftLaunchArgs.value.trim() !== normalizedInitialArgs.value ||
    draftExecutablePath.value.trim() !== (props.executablePath ?? '').trim() ||
    (draftCover.value ?? null) !== (props.cover ?? null)
  )
})

function syncDraftFromProps() {
  draftProton.value = initialLayerId.value
  draftLaunchArgs.value = normalizedInitialArgs.value
  draftExecutablePath.value = (props.executablePath ?? '').trim()
  draftCover.value = props.cover ?? null
  customPickedExes.value = []
}

async function applyRequestedFocus() {
  if (!props.open || !props.focusField) return

  await nextTick()
  if (!props.open) return
  if (props.focusField === 'proton') {
    protonSelectRef.value?.focus?.()
  } else if (props.focusField === 'launch-params') {
    launchArgsInputRef.value?.focus?.()
  } else if (props.focusField === 'executable') {
    executableSelectRef.value?.focus?.()
  }
}

function handleDrawerAfterEnter() {
  hasEntered.value = true
  void applyRequestedFocus()
}

async function browseExecutableFile() {
  if (isPickingFile.value) return
  isPickingFile.value = true

  try {
    const selected = await invoke<string | null>('pick_game_file', {
      prefixGameId: props.gameId || null,
    })
    if (!props.open) return
    if (selected) {
      if (!customPickedExes.value.includes(selected)) {
        customPickedExes.value = [...customPickedExes.value, selected]
      }
      draftExecutablePath.value = selected
    }
  } catch {
    if (props.open) {
      fallbackExeInputRef.value?.click()
    }
  } finally {
    isPickingFile.value = false
  }
}

function handleExecutableSelect(value: string | number) {
  const strValue = String(value)
  if (strValue === BROWSE_EXE_OPTION) {
    void browseExecutableFile()
    return
  }
  draftExecutablePath.value = strValue
}

function handleFallbackExeChange(event: Event) {
  const input = event.target as HTMLInputElement
  const file = input.files?.[0] as (File & { path?: string }) | undefined
  input.value = ''
  if (!file) return

  const resolvedPath = file.path?.trim() || file.name
  if (resolvedPath) {
    if (!customPickedExes.value.includes(resolvedPath)) {
      customPickedExes.value = [...customPickedExes.value, resolvedPath]
    }
    draftExecutablePath.value = resolvedPath
  }
}

async function handlePickCover() {
  if (isPickingFile.value) return
  isPickingFile.value = true

  try {
    const selected = await invoke<string | null>('pick_cover_image')
    if (!props.open) return
    if (selected) {
      draftCover.value = selected
    }
  } catch {
    if (props.open) {
      fallbackCoverInputRef.value?.click()
    }
  } finally {
    isPickingFile.value = false
  }
}

function handleFallbackCoverChange(event: Event) {
  const input = event.target as HTMLInputElement
  const file = input.files?.[0]
  input.value = ''
  if (!file) return

  const reader = new FileReader()
  reader.onload = () => {
    if (typeof reader.result === 'string' && props.open) {
      draftCover.value = reader.result
    }
  }
  reader.readAsDataURL(file)
}

function handleRemoveCover() {
  draftCover.value = null
}

watch(
  () => props.open,
  (isOpen) => {
    if (isOpen) {
      hasEntered.value = false
      syncDraftFromProps()
    } else {
      hasEntered.value = false
    }
  }
)

watch(
  () => props.focusField,
  () => {
    if (props.open && hasEntered.value) {
      void applyRequestedFocus()
    }
  }
)

function handleOpenLogs() {
  emit('update:open', false)
  emit('open-logs')
}

function handleSave() {
  emit('save', {
    protonVersion: draftProton.value,
    launchArgs: draftLaunchArgs.value.trim(),
    executablePath: draftExecutablePath.value.trim(),
    cover: draftCover.value,
  })
  emit('update:open', false)
}
</script>

<template>
  <BaseDrawer
    :open="props.open"
    title="Настройки игры"
    @update:open="emit('update:open', $event)"
    @after-enter="handleDrawerAfterEnter"
  >
    <div class="game-settings-drawer">
      <div class="game-settings-fields">
        <div class="settings-field">
          <label class="settings-label text-body-medium">Слой совместимости</label>
          <BaseSelect
            ref="protonSelectRef"
            v-model="draftProton"
            :options="protonOptions"
            placeholder="Выберите слой совместимости"
          />
        </div>

        <div class="settings-field">
          <label class="settings-label text-body-medium">Параметры запуска</label>
          <BaseInput
            ref="launchArgsInputRef"
            v-model="draftLaunchArgs"
            placeholder="KEY=VALUE %command% --arg"
          />
        </div>

        <div class="settings-field">
          <label class="settings-label text-body-medium">Exe для запуска</label>
          <BaseSelect
            ref="executableSelectRef"
            :model-value="draftExecutablePath"
            :options="exeOptions"
            placeholder="Не выбран"
            @update:model-value="handleExecutableSelect"
          />
        </div>

        <div class="settings-field">
          <label class="settings-label text-body-medium">Логи последнего запуска</label>
          <div class="launch-logs-action">
            <BaseButton
              variant="secondary"
              size="md"
              icon-name="List"
              @click="handleOpenLogs"
            >
              Показать
            </BaseButton>
          </div>
        </div>

        <div class="settings-field">
          <label class="settings-label text-body-medium">Обложка игры:</label>
          <div class="cover-preview-box">
            <GameCover
              :cover="draftCover"
              :title="props.gameTitle || 'Обложка игры'"
              aspect-ratio="3 / 4"
            />
          </div>
          <div class="cover-actions">
            <button
              type="button"
              class="cover-action-btn text-body-small"
              @click="handlePickCover"
            >
              <img src="@/assets/icons/stylized/Edit-Stylized.svg" alt="" />
              <span>Изменить</span>
            </button>
            <button
              type="button"
              class="cover-action-btn text-body-small"
              :disabled="!draftCover"
              @click="handleRemoveCover"
            >
              <img src="@/assets/icons/stylized/Basket-Stylized.svg" alt="" />
              <span>Удалить</span>
            </button>
          </div>
        </div>
      </div>

      <div class="game-settings-footer">
        <BaseButton
          variant="primary"
          size="lg"
          block
          :disabled="!isDirty"
          @click="handleSave"
        >
          Сохранить изменения
        </BaseButton>
      </div>

      <input
        ref="fallbackExeInputRef"
        type="file"
        accept=".exe,.msi,.bat,.sh,.AppImage"
        class="sr-only-input"
        @change="handleFallbackExeChange"
      />
      <input
        ref="fallbackCoverInputRef"
        type="file"
        accept=".png,.jpg,.jpeg,.webp,image/png,image/jpeg,image/webp"
        class="sr-only-input"
        @change="handleFallbackCoverChange"
      />
    </div>
  </BaseDrawer>
</template>

<style scoped>
.game-settings-drawer {
  display: flex;
  flex-direction: column;
  justify-content: space-between;
  height: 100%;
  gap: 24px;
}

.game-settings-fields {
  display: flex;
  flex-direction: column;
  gap: 20px;
}

.settings-field {
  display: flex;
  flex-direction: column;
  gap: 8px;
}

.settings-label {
  color: var(--color-text-default);
}

.launch-logs-action {
  display: flex;
  align-items: center;
}

.cover-preview-box {
  width: 184px;
  border-radius: var(--radius-default);
  overflow: hidden;
  border: 1px solid var(--color-border-secondary);
}

.cover-actions {
  display: flex;
  align-items: center;
  gap: 12px;
  margin-top: 4px;
}

.cover-action-btn {
  display: inline-flex;
  align-items: center;
  justify-content: center;
  gap: 8px;
  height: 36px;
  padding: 0 14px;
  background-color: var(--color-surface-medium);
  border: 1px solid var(--color-border-secondary);
  border-radius: var(--radius-default);
  color: var(--color-text-default);
  font-family: inherit;
  cursor: pointer;
  transition: background-color 0.15s ease, border-color 0.15s ease, opacity 0.15s ease;
}

.cover-action-btn:hover:not(:disabled) {
  background-color: var(--color-surface-soft);
  border-color: var(--color-border-default);
}

.cover-action-btn:disabled {
  opacity: 0.45;
  cursor: not-allowed;
}

.cover-action-btn img {
  width: 16px;
  height: 16px;
  display: block;
}

.game-settings-footer {
  margin-top: auto;
  padding-top: 16px;
}

.sr-only-input {
  display: none;
}
</style>
