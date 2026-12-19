<script setup lang="ts">
interface Props {
  modelValue: string
  label?: string
  placeholder?: string
  rows?: number
  disabled?: boolean
}

withDefaults(defineProps<Props>(), {
  label: '',
  placeholder: '',
  rows: 4,
  disabled: false
})

defineEmits<{
  (e: 'update:modelValue', value: string): void
}>()
</script>

<template>
  <div class="base-textarea-wrapper" :class="{ 'is-disabled': disabled }">
    <!-- Лейбл сверху (если передан) -->
    <label v-if="label" class="textarea-label">{{ label }}</label>

    <!-- Контейнер текстовой области -->
    <div class="textarea-container">
      <textarea
          :value="modelValue"
          :placeholder="placeholder"
          :rows="rows"
          :disabled="disabled"
          class="textarea-element"
          @input="$emit('update:modelValue', ($event.target as HTMLTextAreaElement).value)"
      />
    </div>
  </div>
</template>

<style scoped>
.base-textarea-wrapper {
  display: flex;
  flex-direction: column;
  gap: 8px;
  width: 100%;
}

.base-textarea-wrapper.is-disabled {
  opacity: 0.5;
  cursor: not-allowed;
}

.textarea-label {
  font-size: var(--font-size-body-medium, 18px);
  font-weight: 400;
  color: var(--color-text-default);
}

.textarea-container {
  position: relative;
  display: flex;
  width: 100%;
  background-color: var(--color-surface-medium);
  border: 1px solid var(--color-border-secondary);
  border-radius: var(--radius-default, 8px);
  transition: border-color 0.2s ease, background-color 0.2s ease;
  box-sizing: border-box;
  overflow: hidden;
}

.textarea-container:hover:not(:has(textarea:disabled)) {
  border-color: var(--color-border-inverse);
}

.textarea-container:focus-within {
  border-color: var(--color-border-primary);
  background-color: var(--color-surface-soft);
}

.textarea-element {
  width: 100%;
  padding: 12px 16px;
  background: transparent;
  border: none;
  outline: none;
  /* Крупный базовый текст по дизайн-системе */
  font-size: var(--font-size-body-medium, 18px);
  line-height: var(--line-height-body-medium, 24px);
  color: var(--color-text-default);
  font-family: inherit;
  resize: vertical; /* Позволяет пользователю при желании менять высоту */
  box-sizing: border-box;
  min-height: 100px;
}

.textarea-element::placeholder {
  color: var(--color-text-secondary);
}
</style>