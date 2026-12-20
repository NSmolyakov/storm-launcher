<script setup lang="ts">
import { ref, computed, onMounted, onUnmounted } from 'vue'

interface Option {
  label: string
  value: string | number
}

interface Props {
  modelValue: string | number
  options: Option[]
  label?: string
  placeholder?: string
  disabled?: boolean
  iconName?: string
}

const props = withDefaults(defineProps<Props>(), {
  label: '',
  placeholder: 'Выберите значение',
  disabled: false,
  iconName: undefined
})

const emit = defineEmits<{
  (e: 'update:modelValue', value: string | number): void
  (e: 'change', value: string | number): void
}>()

const isOpen = ref(false)
const selectRef = ref<HTMLElement | null>(null)
const triggerRef = ref<HTMLElement | null>(null)

const icons = import.meta.glob('../../assets/icons/stylized/*.svg', {
  eager: true,
  import: 'default'
}) as Record<string, string>

const getIconUrl = (name: string) => {
  const cleanName = name.replace(/-(Styled|Dark|Light)$/i, '')
  return (
      icons[`../../assets/icons/stylized/${cleanName}-Styled.svg`] ??
      icons[`../../assets/icons/stylized/${cleanName}.svg`] ??
      ''
  )
}

const selectedLabel = computed(() => {
  const option = props.options.find(opt => opt.value === props.modelValue)
  return option ? option.label : ''
})

const chevronSrc = computed(() => {
  if (!props.iconName) return ''
  return getIconUrl(props.iconName)
})

const toggleOpen = () => {
  if (props.disabled) return
  isOpen.value = !isOpen.value
}

const handleTriggerKeydown = (event: KeyboardEvent) => {
  if (props.disabled) return
  if (event.key === 'Enter' || event.key === ' ') {
    event.preventDefault()
    toggleOpen()
  } else if (event.key === 'Escape' && isOpen.value) {
    event.preventDefault()
    event.stopPropagation()
    isOpen.value = false
  }
}

defineExpose({
  focus: () => triggerRef.value?.focus(),
})

const selectOption = (option: Option) => {
  emit('update:modelValue', option.value)
  emit('change', option.value)
  isOpen.value = false
}

const handleClickOutside = (event: MouseEvent) => {
  if (selectRef.value && !selectRef.value.contains(event.target as Node)) {
    isOpen.value = false
  }
}

onMounted(() => {
  document.addEventListener('click', handleClickOutside)
})

onUnmounted(() => {
  document.removeEventListener('click', handleClickOutside)
})
</script>

<template>
  <div ref="selectRef" class="base-select-wrapper" :class="{ 'is-disabled': disabled }">
    <label v-if="label" class="select-label">{{ label }}</label>

    <div
        ref="triggerRef"
        class="select-trigger"
        :class="{ 'is-open': isOpen }"
        role="combobox"
        :aria-expanded="isOpen"
        :aria-disabled="disabled || undefined"
        :tabindex="disabled ? -1 : 0"
        @click="toggleOpen"
        @keydown="handleTriggerKeydown"
    >
      <span class="select-value" :class="{ 'is-placeholder': !selectedLabel }">
        {{ selectedLabel || placeholder }}
      </span>

      <span class="select-chevron" :class="{ rotated: isOpen }" aria-hidden="true">
        <slot name="icon">
          <img v-if="chevronSrc" :src="chevronSrc" alt="" />
          <svg
              v-else
              width="16"
              height="16"
              viewBox="0 0 16 16"
              fill="none"
              xmlns="http://www.w3.org/2000/svg"
          >
            <path
                d="M4 6l4 4 4-4"
                stroke="currentColor"
                stroke-width="1.5"
                stroke-linecap="round"
                stroke-linejoin="round"
            />
          </svg>
        </slot>
      </span>
    </div>

    <transition name="dropdown">
      <div v-if="isOpen" class="select-dropdown">
        <div
            v-for="option in options"
            :key="option.value"
            class="select-option"
            :class="{ 'is-selected': option.value === modelValue }"
            @click="selectOption(option)"
        >
          {{ option.label }}
        </div>
      </div>
    </transition>
  </div>
</template>

<style scoped>
.base-select-wrapper {
  position: relative;
  display: flex;
  flex-direction: column;
  gap: 8px;
  width: 100%;
  user-select: none;
}

.base-select-wrapper.is-disabled {
  opacity: 0.5;
  pointer-events: none;
}

.select-label {
  font-size: var(--font-size-body-medium, 14px);
  line-height: var(--line-height-body-medium, 20px);
  font-weight: 400;
  color: var(--color-text-default);
}

.select-trigger {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 12px;
  height: 48px;
  padding: 0 16px;
  background-color: var(--color-surface-medium);
  border: 1px solid var(--color-border-secondary);
  border-radius: var(--radius-default, 8px);
  cursor: pointer;
  font-size: var(--font-size-body-medium, 16px);
  line-height: var(--line-height-body-medium, 24px);
  color: var(--color-text-default);
  transition: border-color 0.15s ease, background-color 0.15s ease;
  box-sizing: border-box;
}

.select-trigger:hover {
  border-color: var(--color-border-default);
}

.select-trigger:focus,
.select-trigger:focus-visible {
  outline: none;
  border-color: var(--color-border-primary);
}

.select-trigger.is-open {
  border-color: var(--color-border-primary);
  background-color: var(--color-surface-soft);
}

.select-value {
  min-width: 0;
  overflow: hidden;
  text-overflow: ellipsis;
  white-space: nowrap;
}

.is-placeholder {
  color: var(--color-text-secondary);
}

.select-chevron {
  display: inline-flex;
  align-items: center;
  justify-content: center;
  flex-shrink: 0;
  width: 20px;
  height: 20px;
  color: var(--color-text-secondary);
  transition: transform 0.15s ease, color 0.15s ease;
}

.select-trigger:hover .select-chevron,
.select-trigger.is-open .select-chevron {
  color: var(--color-text-default);
}

.select-chevron.rotated {
  transform: rotate(180deg);
}

.select-chevron img,
.select-chevron :deep(svg) {
  width: 100%;
  height: 100%;
  object-fit: contain;
  display: block;
}

.select-dropdown {
  position: absolute;
  top: calc(100% + 6px);
  left: 0;
  width: 100%;
  max-height: 260px;
  overflow-y: auto;
  background-color: var(--color-surface-default);
  border: 1px solid var(--color-border-secondary);
  border-radius: var(--radius-default, 8px);
  box-shadow: 0 12px 24px rgba(0, 0, 0, 0.45);
  z-index: 100;
  box-sizing: border-box;
}

.select-option {
  padding: 12px 16px;
  font-size: var(--font-size-body-medium, 16px);
  line-height: var(--line-height-body-medium, 24px);
  color: var(--color-text-default);
  cursor: pointer;
  transition: background-color 0.15s ease;
}

.select-option:hover {
  background-color: var(--color-surface-medium);
}

.select-option.is-selected {
  background-color: var(--color-surface-accent);
  color: var(--color-text-inverse);
}

.dropdown-enter-active,
.dropdown-leave-active {
  transition: opacity 0.15s ease, transform 0.15s ease;
}

.dropdown-enter-from,
.dropdown-leave-to {
  opacity: 0;
  transform: translateY(-4px);
}
</style>