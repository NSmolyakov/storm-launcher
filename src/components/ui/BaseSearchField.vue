<script setup lang="ts">
import { ref } from 'vue'

interface Props {
  modelValue?: string
  placeholder?: string
  disabled?: boolean
}

const props = withDefaults(defineProps<Props>(), {
  modelValue: '',
  placeholder: 'Название игры, разработчик, издатель',
  disabled: false
})

const emit = defineEmits<{
  (e: 'update:modelValue', value: string): void
  (e: 'clear'): void
  (e: 'focus', event: FocusEvent): void
  (e: 'blur', event: FocusEvent): void
}>()

const inputRef = ref<HTMLInputElement | null>(null)
const isFocused = ref(false)

const handleInput = (event: Event) => {
  const target = event.target as HTMLInputElement
  emit('update:modelValue', target.value)
}

const handleFocus = (event: FocusEvent) => {
  isFocused.value = true
  emit('focus', event)
}

const handleBlur = (event: FocusEvent) => {
  isFocused.value = false
  emit('blur', event)
}

const clearInput = () => {
  emit('update:modelValue', '')
  emit('clear')
  inputRef.value?.focus()
}

defineExpose({
  focus: () => inputRef.value?.focus(),
  blur: () => inputRef.value?.blur()
})
</script>

<template>
  <div
      class="base-search-field"
      :class="{
      'is-focused': isFocused,
      'is-filled': Boolean(modelValue),
      'is-disabled': disabled
    }"
  >
    <!-- Кастомная иконка из твоего пака (или дефолтный SVG через слот) -->
    <div class="search-icon-wrapper">
      <slot name="icon">
        <svg class="search-icon" viewBox="0 0 20 20" fill="none" xmlns="http://www.w3.org/2000/svg">
          <path
              d="M9 17A8 8 0 1 0 9 1a8 8 0 0 0 0 16zM19 19l-4.35-4.35"
              stroke="currentColor"
              stroke-width="1.5"
              stroke-linecap="round"
              stroke-linejoin="round"
          />
        </svg>
      </slot>
    </div>

    <!-- Текстовый инпут -->
    <input
        ref="inputRef"
        type="text"
        :value="modelValue"
        :placeholder="placeholder"
        :disabled="disabled"
        class="search-input"
        @input="handleInput"
        @focus="handleFocus"
        @blur="handleBlur"
    />

    <!-- Кнопка очистки текста (при наличии введенного значения) -->
    <button
        v-if="modelValue && !disabled"
        type="button"
        class="clear-button"
        tabindex="-1"
        @click="clearInput"
    >
      <svg class="clear-icon" viewBox="0 0 16 16" fill="none">
        <path d="M4 12L12 4M4 4l8 8" stroke="currentColor" stroke-width="1.5" stroke-linecap="round"/>
      </svg>
    </button>
  </div>
</template>

<style scoped>
.base-search-field {
  display: flex;
  align-items: center;
  gap: 12px;
  width: 100%;
  height: 48px;
  padding: 4px 16px;
  background-color: var(--color-surface-medium);
  border-radius: var(--radius-default, 8px);
  border: 1px solid transparent;
  box-sizing: border-box;
  transition: background-color 0.15s ease, border-color 0.15s ease, box-shadow 0.15s ease;
}

/* Ховер и фокус состояния */
.base-search-field:hover:not(.is-disabled) {
  background-color: var(--color-surface-soft, rgba(255, 255, 255, 0.06));
}

.base-search-field.is-focused {
  border-color: var(--color-border-primary, rgba(255, 255, 255, 0.2));
  background-color: var(--color-surface-medium);
}

/* Иконка поиска */
.search-icon-wrapper {
  display: flex;
  align-items: center;
  justify-content: center;
  flex-shrink: 0;
  width: 20px;
  height: 20px;
  color: var(--color-text-secondary);
  transition: color 0.15s ease;
}

.base-search-field.is-focused .search-icon-wrapper,
.base-search-field.is-filled .search-icon-wrapper {
  color: var(--color-text-default);
}

.search-icon {
  width: 100%;
  height: 100%;
}

/* Поле ввода текста */
.search-input {
  flex: 1;
  width: 100%;
  height: 100%;
  background: transparent;
  border: none;
  outline: none;
  color: var(--color-text-default);
  font-size: var(--color-surface-medium);
  font-family: inherit;
  caret-color: var(--color-text-default);
}

.search-input::placeholder {
  color: var(--color-text-secondary);
  user-select: none;
}

/* Кнопка сброса (Крестик) */
.clear-button {
  display: flex;
  align-items: center;
  justify-content: center;
  background: transparent;
  border: none;
  padding: 0;
  width: 18px;
  height: 18px;
  color: var(--color-text-secondary);
  cursor: pointer;
  border-radius: 50%;
  transition: color 0.15s ease, background-color 0.15s ease;
}

.clear-button:hover {
  color: var(--color-text-default);
  background-color: rgba(255, 255, 255, 0.1);
}

.clear-icon {
  width: 12px;
  height: 12px;
}

/* Disabled состояние */
.base-search-field.is-disabled {
  opacity: 0.5;
  cursor: not-allowed;
}

.base-search-field.is-disabled .search-input {
  cursor: not-allowed;
}
</style>