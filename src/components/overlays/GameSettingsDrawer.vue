<script setup lang="ts">
import { computed, nextTick, ref, watch } from 'vue'
import BaseDrawer from '@/components/ui/BaseDrawer.vue'
import BaseSelect from '@/components/ui/BaseSelect.vue'
import BaseInput from '@/components/ui/BaseInput.vue'
import BaseButton from '@/components/ui/BaseButton.vue'
import type { DropdownOption } from '@/types/dropdown'

export type GameSettingsFocusField = 'proton' | 'launch-params' | null

const props = withDefaults(
    defineProps<{
      open: boolean
      gameId?: string
      gameTitle?: string
      protonVersion?: string
      launchParams?: string
      focusField?: GameSettingsFocusField
    }>(),
    {
      gameId: '',
      gameTitle: '',
      protonVersion: 'Proton Cachy OS latest',
      launchParams: 'Отсутствуют',
      focusField: null,
    }
)

const emit = defineEmits<{
  (e: 'update:open', value: boolean): void
  (e: 'save', payload: { protonVersion: string; launchParams: string }): void
}>()

const protonOptions: DropdownOption[] = [
  { label: 'Proton Cachy OS latest', value: 'Proton Cachy OS latest' },
  { label: 'Proton Experimental', value: 'Proton Experimental' },
  { label: 'GE-Proton (latest)', value: 'GE-Proton (latest)' },
]

const draftProton = ref('')
const draftLaunchParams = ref('')

const protonFieldRef = ref<HTMLElement | { focus?: () => void; $el?: HTMLElement } | null>(null)
const launchParamsFieldRef = ref<HTMLElement | { focus?: () => void; $el?: HTMLElement } | null>(null)

const normalizedInitialParams = computed(() =>
    props.launchParams === 'Отсутствуют' ? '' : props.launchParams
)

const isDirty = computed(() => {
  return (
      draftProton.value !== props.protonVersion ||
      draftLaunchParams.value.trim() !== normalizedInitialParams.value.trim()
  )
})

function syncDraftFromProps() {
  draftProton.value = props.protonVersion || 'Proton Cachy OS latest'
  draftLaunchParams.value = normalizedInitialParams.value
}

function focusTargetElement(
    target: HTMLElement | { focus?: () => void; $el?: HTMLElement } | null
) {
  if (!target) return

  if (typeof (target as { focus?: () => void }).focus === 'function') {
    ;(target as { focus: () => void }).focus()
    return
  }

  const root = (target as { $el?: HTMLElement }).$el ?? (target as HTMLElement)
  const focusable = root?.querySelector<HTMLElement>(
      'button:not([disabled]), input:not([disabled]), select:not([disabled]), textarea:not([disabled]), [tabindex]:not([tabindex="-1"])'
  )
  focusable?.focus()
}

async function applyRequestedFocus() {
  if (!props.open || !props.focusField) return

  await nextTick()
  setTimeout(() => {
    if (!props.open) return
    if (props.focusField === 'proton') {
      focusTargetElement(protonFieldRef.value)
    } else if (props.focusField === 'launch-params') {
      focusTargetElement(launchParamsFieldRef.value)
    }
  }, 60)
}

watch(
    () => props.open,
    (isOpen) => {
      if (isOpen) {
        syncDraftFromProps()
        void applyRequestedFocus()
      }
    }
)

watch(
    () => props.focusField,
    () => {
      if (props.open) {
        void applyRequestedFocus()
      }
    }
)

function handleSave() {
  emit('save', {
    protonVersion: draftProton.value,
    launchParams: draftLaunchParams.value.trim() || 'Отсутствуют',
  })
  emit('update:open', false)
}
</script>

<template>
  <BaseDrawer
      :open="props.open"
      title="Настройки игры"
      @update:open="emit('update:open', $event)"
  >
    <div class="game-settings-drawer">
      <div class="game-settings-fields">
        <div ref="protonFieldRef" class="settings-field">
          <label class="settings-label text-body-medium">Слой совместимости</label>
          <BaseSelect
              v-model="draftProton"
              :options="protonOptions"
              placeholder="Выберите слой совместимости"
          />
        </div>

        <div ref="launchParamsFieldRef" class="settings-field">
          <label class="settings-label text-body-medium">Параметры запуска</label>
          <BaseInput
              v-model="draftLaunchParams"
              placeholder="Параметры запуска"
          />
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

.game-settings-footer {
  margin-top: auto;
  padding-top: 16px;
}

</style>