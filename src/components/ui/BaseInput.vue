<script setup lang="ts">
import { ref } from 'vue'

interface Props {
  modelValue: string
  label?: string
  placeholder?: string
  type?: string
  disabled?: boolean
  iconName?: string
  iconClickable?: boolean
  iconAriaLabel?: string
}

withDefaults(defineProps<Props>(), {
  label: '',
  placeholder: '',
  type: 'text',
  disabled: false,
  iconName: undefined,
  iconClickable: false,
  iconAriaLabel: 'Action'
})

const emit = defineEmits<{
  (e: 'update:modelValue', value: string): void
  (e: 'icon-click', event: MouseEvent): void
}>()

const getIconUrl = (name: string) => {
  return new URL(`../../assets/icons/stylized/${name}-Stylized.svg`, import.meta.url).href
}

const inputRef = ref<HTMLInputElement | null>(null)

const handleIconClick = (e: MouseEvent) => {
  if (!e.currentTarget) return
  emit('icon-click', e)
}

defineExpose({
  focus: () => inputRef.value?.focus(),
})
</script>

<template>
  <div class="base-input-wrapper" :class="{ 'is-disabled': disabled }">
    <label v-if="label" class="input-label">{{ label }}</label>

    <div class="input-container">
      <input
          ref="inputRef"
          :type="type"
          :value="modelValue"
          :placeholder="placeholder"
          :disabled="disabled"
          class="input-element"
          @input="$emit('update:modelValue', ($event.target as HTMLInputElement).value)"
      />

      <button
          v-if="($slots.icon || iconName) && iconClickable"
          type="button"
          class="input-icon is-button"
          :disabled="disabled"
          :aria-label="iconAriaLabel"
          @click="handleIconClick"
      >
        <slot name="icon">
          <img :src="getIconUrl(iconName!)" alt="" aria-hidden="true" />
        </slot>
      </button>

      <span
          v-else-if="$slots.icon || iconName"
          class="input-icon"
          aria-hidden="true"
      >
        <slot name="icon">
          <img :src="getIconUrl(iconName!)" alt="" />
        </slot>
      </span>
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
  pointer-events: none;
}

.input-label {
  font-size: var(--font-size-body-medium, 14px);
  line-height: var(--line-height-body-medium, 20px);
  color: var(--color-text-default);
}

.input-container {
  position: relative;
  display: flex;
  align-items: center;
  width: 100%;
  min-height: 48px;
  background-color: var(--color-surface-medium);
  border: 1px solid var(--color-border-secondary);
  border-radius: var(--radius-default, 8px);
  transition: border-color 0.15s ease, background-color 0.15s ease;
  box-sizing: border-box;
}

.input-container:hover:not(:has(input:disabled)) {
  border-color: var(--color-border-default);
}

.input-container:focus-within {
  border-color: var(--color-border-primary);
  background-color: var(--color-surface-soft);
}

.input-element {
  flex: 1;
  min-width: 0;
  height: 46px;
  padding: 0 16px;
  background: transparent;
  border: none;
  outline: none;
  font-size: var(--font-size-body-medium, 16px);
  line-height: var(--line-height-body-medium, 24px);
  color: var(--color-text-default);
  font-family: inherit;
  box-sizing: border-box;
}

.input-element::placeholder {
  color: var(--color-text-secondary);
}

.input-icon {
  display: inline-flex;
  align-items: center;
  justify-content: center;
  flex-shrink: 0;
  width: 20px;
  height: 20px;
  margin-right: 14px;
  color: var(--color-text-secondary);
}

.input-icon.is-button {
  width: 36px;
  height: 36px;
  margin-right: 6px;
  padding: 0;
  background: transparent;
  border: none;
  border-radius: calc(var(--radius-default, 8px) - 2px);
  cursor: pointer;
  transition: color 0.15s ease, background-color 0.15s ease;
}

.input-icon.is-button:hover:not(:disabled) {
  color: var(--color-text-default);
  background-color: var(--color-surface-soft);
}

.input-icon :deep(svg),
.input-icon img {
  width: 20px;
  height: 20px;
  object-fit: contain;
  display: block;
}

.input-container:has(.input-icon) .input-element {
  padding-right: 8px;
}
</style>