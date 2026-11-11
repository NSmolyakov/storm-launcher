<script setup lang="ts">
interface Props {
  modelValue: string
  label?: string
  placeholder?: string
  type?: string
  disabled?: boolean
}

withDefaults(defineProps<Props>(), {
  label: '',
  placeholder: '',
  type: 'text',
  disabled: false
})

defineEmits<{
  (e: 'update:modelValue', value: string): void
  (e: 'icon-click'): void
}>()
</script>

<template>
  <div class="base-input-wrapper" :class="{ 'is-disabled': disabled }">
    <!-- Лейбл сверху (если передан) -->
    <label v-if="label" class="input-label">{{ label }}</label>

    <!-- Контейнер самого инпута и иконки -->
    <div class="input-container">
      <input
          :type="type"
          :value="modelValue"
          :placeholder="placeholder"
          :disabled="disabled"
          class="input-element"
          @input="$emit('update:modelValue', ($event.target as HTMLInputElement).value)"
      />

      <!-- Слот или триггер для иконки справа (например, обзор файла) -->
      <div v-if="$slots.icon" class="input-icon" @click="$emit('icon-click')">
        <slot name="icon" />
      </div>
    </div>
  </div>
</template>

<style scoped>
.base-input-wrapper {
  display: flex;
  flex-direction: column;
  gap: 8px;
  width: 100%;
}

.base-input-wrapper.is-disabled {
  opacity: 0.5;
  cursor: not-allowed;
}

.input-label {
  font-size: 16px;
  font-weight: 400;
  color: var(--color-text-default);
}

.input-container {
  position: relative;
  display: flex;
  align-items: center;
  width: 100%;
  background-color: var(--color-surface-medium);
  border: 1px solid var(--color-border-default);
  border-radius: var(--radius-default, 8px);
  transition: border-color 0.2s ease, background-color 0.2s ease;
  box-sizing: border-box;
}

.input-container:hover:not(:has(input:disabled)) {
  border-color: var(--color-border-inverse);
}

.input-container:focus-within {
  border-color: var(--color-border-primary);
  background-color: var(--color-surface-soft);
}

.input-element {
  width: 100%;
  height: 48px;
  padding: 0 16px;
  background: transparent;
  border: none;
  outline: none;
  /* Строго по дизайн-системе: крупный базовый текст 18px */
  font-size: var(--font-size-body-medium, 18px);
  line-height: var(--line-height-body-medium, 24px);
  color: var(--color-text-default);
  font-family: inherit;
  box-sizing: border-box;
}

.input-element::placeholder {
  color: var(--color-text-secondary);
}

.input-icon {
  display: flex;
  align-items: center;
  justify-content: center;
  padding-right: 16px;
  color: var(--color-text-secondary);
  cursor: pointer;
  transition: color 0.2s ease;
}

.input-icon:hover {
  color: var(--color-text-default);
}
</style>