<script setup lang="ts">
import { computed, nextTick, onBeforeUnmount, ref, watch } from 'vue'

export interface DropdownOption {
  label: string
  value: string
  meta?: string
  disabled?: boolean
}

interface Props {
  options: DropdownOption[]
  modelValue?: string | null
  placeholder?: string
  align?: 'left' | 'right'
  disabled?: boolean
}

const props = withDefaults(defineProps<Props>(), {
  modelValue: null,
  placeholder: 'Выбрать',
  align: 'left',
  disabled: false,
})

const emit = defineEmits<{
  'update:modelValue': [value: string]
  select: [option: DropdownOption]
}>()

const isOpen = ref(false)
const triggerRef = ref<HTMLElement | null>(null)
const menuRef = ref<HTMLElement | null>(null)
const menuStyle = ref<Record<string, string>>({})

const selectedOption = computed(() =>
    props.options.find((opt) => opt.value === props.modelValue) ?? null
)

function updatePosition() {
  const trigger = triggerRef.value
  if (!trigger) return

  const rect = trigger.getBoundingClientRect()
  const gap = 6
  const top = Math.round(rect.bottom + gap)

  if (props.align === 'right') {
    const right = Math.max(8, Math.round(window.innerWidth - rect.right))
    menuStyle.value = {
      top: `${top}px`,
      right: `${right}px`,
      minWidth: `${Math.max(180, Math.round(rect.width))}px`,
    }
  } else {
    const left = Math.max(8, Math.round(rect.left))
    menuStyle.value = {
      top: `${top}px`,
      left: `${left}px`,
      minWidth: `${Math.max(180, Math.round(rect.width))}px`,
    }
  }
}

function openMenu() {
  if (props.disabled) return
  isOpen.value = true
  nextTick(() => updatePosition())
}

function closeMenu() {
  isOpen.value = false
}

function toggleMenu() {
  if (isOpen.value) {
    closeMenu()
  } else {
    openMenu()
  }
}

function selectOption(option: DropdownOption) {
  if (option.disabled) return
  emit('update:modelValue', option.value)
  emit('select', option)
  closeMenu()
}

function handleDocumentClick(event: MouseEvent) {
  const target = event.target as Node | null
  if (!target) return
  if (triggerRef.value?.contains(target) || menuRef.value?.contains(target)) {
    return
  }
  closeMenu()
}

function handleKeydown(event: KeyboardEvent) {
  if (event.key === 'Escape' && isOpen.value) {
    closeMenu()
    triggerRef.value?.focus()
  }
}

watch(isOpen, (open) => {
  if (open) {
    window.addEventListener('mousedown', handleDocumentClick, true)
    window.addEventListener('keydown', handleKeydown)
    window.addEventListener('resize', updatePosition)
    window.addEventListener('scroll', updatePosition, true)
  } else {
    window.removeEventListener('mousedown', handleDocumentClick, true)
    window.removeEventListener('keydown', handleKeydown)
    window.removeEventListener('resize', updatePosition)
    window.removeEventListener('scroll', updatePosition, true)
  }
})

onBeforeUnmount(() => {
  window.removeEventListener('mousedown', handleDocumentClick, true)
  window.removeEventListener('keydown', handleKeydown)
  window.removeEventListener('resize', updatePosition)
  window.removeEventListener('scroll', updatePosition, true)
})
</script>

<template>
  <div class="base-dropdown" :class="{ 'is-open': isOpen, 'is-disabled': disabled }">
    <button
        ref="triggerRef"
        type="button"
        class="dropdown-trigger"
        :aria-expanded="isOpen"
        :disabled="disabled"
        @click="toggleMenu"
    >
      <slot name="trigger" :selected="selectedOption" :open="isOpen">
        <span class="trigger-label">
          {{ selectedOption ? selectedOption.label : placeholder }}
        </span>
      </slot>
      <span class="trigger-caret" aria-hidden="true">▾</span>
    </button>

    <Teleport to="body">
      <Transition name="dropdown-pop">
        <div
            v-if="isOpen"
            ref="menuRef"
            class="dropdown-menu"
            :style="menuStyle"
            role="listbox"
        >
          <button
              v-for="option in options"
              :key="option.value"
              type="button"
              role="option"
              class="dropdown-item"
              :class="{
              'is-active': option.value === modelValue,
              'is-disabled': option.disabled,
            }"
              :aria-selected="option.value === modelValue"
              :disabled="option.disabled"
              @click="selectOption(option)"
          >
            <span class="item-label">{{ option.label }}</span>
            <span v-if="option.meta" class="item-meta">{{ option.meta }}</span>
          </button>
        </div>
      </Transition>
    </Teleport>
  </div>
</template>

<style scoped>
.base-dropdown {
  display: inline-flex;
  align-items: center;
}

.dropdown-trigger {
  display: inline-flex;
  align-items: center;
  gap: 8px;
  padding: 6px 10px;
  border-radius: 6px;
  border: 1px solid transparent;
  background: transparent;
  color: var(--color-text-default);
  font-size: 14px;
  line-height: 1.2;
  cursor: pointer;
  transition: background-color 0.15s ease, border-color 0.15s ease, color 0.15s ease;
}

.dropdown-trigger:hover:not(:disabled) {
  background: var(--color-surface-soft);
  border-color: var(--color-border-secondary);
}

.base-dropdown.is-open .dropdown-trigger {
  background: var(--color-surface-medium);
  border-color: var(--color-border-primary);
  color: var(--color-text-primary);
}

.dropdown-trigger:disabled {
  opacity: 0.5;
  cursor: not-allowed;
}

.trigger-caret {
  font-size: 11px;
  color: var(--color-text-secondary);
  transition: transform 0.15s ease, color 0.15s ease;
}

.base-dropdown.is-open .trigger-caret {
  transform: rotate(180deg);
  color: var(--color-text-primary);
}

.dropdown-menu {
  position: fixed;
  z-index: 1000;
  display: flex;
  flex-direction: column;
  padding: 6px;
  border-radius: 8px;
  background: var(--color-surface-default);
  border: 1px solid var(--color-border-secondary);
  box-shadow: 0 12px 28px var(--color-surface-strong);
}

.dropdown-item {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 12px;
  width: 100%;
  padding: 8px 10px;
  border: none;
  border-radius: 6px;
  background: transparent;
  color: var(--color-text-default);
  font-size: 13px;
  text-align: left;
  cursor: pointer;
  transition: background-color 0.12s ease, color 0.12s ease;
}

.dropdown-item:hover:not(:disabled) {
  background: var(--color-surface-soft);
  color: var(--color-text-primary);
}

.dropdown-item.is-active {
  background: var(--color-surface-medium);
  color: var(--color-text-primary);
  font-weight: 500;
}

.dropdown-item.is-disabled {
  color: var(--color-surface-disabled);
  cursor: not-allowed;
}

.item-meta {
  font-size: 12px;
  color: var(--color-text-secondary);
}

.dropdown-pop-enter-active,
.dropdown-pop-leave-active {
  transition: opacity 0.14s ease, transform 0.14s ease;
}

.dropdown-pop-enter-from,
.dropdown-pop-leave-to {
  opacity: 0;
  transform: translateY(-4px);
}
</style>