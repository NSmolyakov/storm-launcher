<script setup lang="ts">
interface Props {
  modelValue: boolean
  label?: string
  disabled?: boolean
}

withDefaults(defineProps<Props>(), {
  modelValue: false,
  label: '',
  disabled: false
})

const emit = defineEmits<{
  (e: 'update:modelValue', value: boolean): void
  (e: 'change', value: boolean): void
}>()
</script>

<template>
  <label class="base-checkbox" :class="{ 'is-disabled': disabled }">
    <input
        type="checkbox"
        class="checkbox-native"
        :checked="modelValue"
        :disabled="disabled"
        @change="emit('update:modelValue', ($event.target as HTMLInputElement).checked); emit('change', ($event.target as HTMLInputElement).checked)"
    />

    <!-- Кастомный визуальный бокс чекбокса -->
    <span class="checkbox-box" :class="{ 'is-checked': modelValue }">
      <svg
          v-if="modelValue"
          class="checkbox-icon"
          width="18"
          height="16"
          viewBox="0 0 12 10"
          fill="none"
          xmlns="http://www.w3.org/2000/svg"
      >
        <path d="M1 5L4.5 8.5L11 1.5" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"/>
      </svg>
    </span>

    <!-- Текстовая метка -->
    <span v-if="label || $slots.default" class="checkbox-label">
      <slot>{{ label }}</slot>
    </span>
  </label>
</template>

<style scoped>
.base-checkbox {
  display: inline-flex;
  align-items: center;
  gap: 12px;
  cursor: pointer;
  user-select: none;
  font-size: 14px;
  color: var(--color-text-default);
  transition: opacity 0.15s ease;
}

.base-checkbox.is-disabled {
  opacity: 0.5;
  cursor: not-allowed;
}

/* Скрываем нативный инпут, но оставляем доступным для фокуса/скринридеров */
.checkbox-native {
  position: absolute;
  opacity: 0;
  width: 0;
  height: 0;
  pointer-events: none;
}

/* Кастомный бокс */
.checkbox-box {
  display: flex;
  align-items: center;
  justify-content: center;
  width: 28px;
  height: 28px;
  background-color: var(--color-surface-soft, rgba(255, 255, 255, 0.04));
  border: 2px solid var(--color-border-default);
  border-radius: var(--radius-accent);
  box-sizing: border-box;
  transition: all 0.2s ease;
}

/* Ховер на чекбокс */
.base-checkbox:hover .checkbox-box:not(.is-checked) {
  border-color: rgba(255, 255, 255, 0.4);
  background-color: var(--color-surface-medium, rgba(255, 255, 255, 0.08));
}

/* Фокус с клавиатуры (доступность) */
.checkbox-native:focus-visible + .checkbox-box {
  outline: 2px solid var(--color-border-default, #3b82f6);
  outline-offset: 2px;
}

/* Состояние Checked */
.checkbox-box.is-checked {
  background-color: var(--color-surface-accent, #3b82f6);
  border: none;
  color: #fff;
}

/* Иконка галочки */
.checkbox-icon {
  display: block;
}

/* Метка */
.checkbox-label {
  font-family: inherit;
  font-weight: 400;
  font-size: var(--color-text-default);
  color: var(--color-text-default);
}
</style>