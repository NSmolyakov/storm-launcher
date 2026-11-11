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
}

const props = withDefaults(defineProps<Props>(), {
  label: '',
  placeholder: 'Выберите значение',
  disabled: false
})

const emit = defineEmits<{
  (e: 'update:modelValue', value: string | number): void
  (e: 'change', value: string | number): void
}>()

const isOpen = ref(false)
const selectRef = ref<HTMLElement | null>(null)

// Находим лейбл выбранной опции для отображения в триггере
const selectedLabel = computed(() => {
  const option = props.options.find(opt => opt.value === props.modelValue)
  return option ? option.label : ''
})

const toggleOpen = () => {
  if (props.disabled) return
  isOpen.value = !isOpen.value
}

const selectOption = (option: Option) => {
  emit('update:modelValue', option.value)
  emit('change', option.value)
  isOpen.value = false
}

// Закрытие по клику вне компонента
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
    <!-- Лейбл сверху -->
    <label v-if="label" class="select-label">{{ label }}</label>

    <!-- Основной триггер селекта -->
    <div
        class="select-trigger"
        :class="{ 'is-open': isOpen }"
        @click="toggleOpen"
    >
      <span :class="{ 'is-placeholder': !selectedLabel }">
        {{ selectedLabel || placeholder }}
      </span>

      <!-- Иконка шеврона (меняет направление при открытии) -->
      <svg
          class="select-chevron"
          :class="{ 'rotated': isOpen }"
          width="16"
          height="16"
          viewBox="0 0 16 16"
          fill="none"
          xmlns="http://www.w3.org/2000/svg"
      >
        <path d="M4 6l4 4 4-4" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round"/>
      </svg>
    </div>

    <!-- Выпадающий список опций -->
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
  cursor: not-allowed;
}

.select-label {
  font-size: 16px;
  font-weight: 400;
  color: var(--color-text-default);
}

.select-trigger {
  display: flex;
  align-items: center;
  justify-content: space-between;
  height: 48px;
  padding: 0 16px;
  background-color: var(--color-surface-medium);
  border: 1px solid var(--color-border-default);
  border-radius: var(--radius-default, 8px);
  cursor: pointer;
  /* Крупный базовый текст 18px по дизайн-системе */
  font-size: var(--font-size-body-medium, 18px);
  line-height: var(--line-height-body-medium, 24px);
  color: var(--color-text-default);
  transition: border-color 0.2s ease, background-color 0.2s ease;
  box-sizing: border-box;
}

.select-trigger:hover:not(.is-disabled) {
  border-color: var(--color-border-inverse);
}

.select-trigger.is-open {
  border-color: var(--color-border-primary);
  background-color: var(--color-surface-soft);
}

.is-placeholder {
  color: var(--color-text-secondary);
}

.select-chevron {
  color: var(--color-text-secondary);
  transition: transform 0.2s ease;
}

.select-chevron.rotated {
  transform: rotate(180deg);
}

/* Выпадающий список */
.select-dropdown {
  position: absolute;
  top: calc(100% + 6px);
  left: 0;
  width: 100%;
  background-color: var(--color-surface-default);
  border: 1px solid var(--color-border-primary);
  border-radius: var(--radius-default, 8px);
  box-shadow: 0 12px 24px rgba(0, 0, 0, 0.4);
  z-index: 100;
  overflow: hidden;
  box-sizing: border-box;
}

.select-option {
  padding: 12px 16px;
  font-size: var(--font-size-body-medium, 18px);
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

/* Анимация появления списка */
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