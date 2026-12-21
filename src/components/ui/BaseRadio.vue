<script setup lang="ts">
import { computed, useId } from 'vue'

type RadioValue = string | number | boolean

const props = withDefaults(
    defineProps<{
      modelValue: RadioValue
      value: RadioValue
      name?: string
      disabled?: boolean
    }>(),
    {
      name: undefined,
      disabled: false,
    }
)

const emit = defineEmits<{
  'update:modelValue': [value: RadioValue]
}>()

const inputId = useId()
const isChecked = computed(() => props.modelValue === props.value)

function onChange() {
  if (props.disabled) return
  emit('update:modelValue', props.value)
}
</script>

<template>
  <label
      :for="inputId"
      class="base-radio"
      :class="{
      'is-checked': isChecked,
      'is-disabled': disabled,
    }"
  >
    <input
        :id="inputId"
        type="radio"
        class="base-radio-input"
        :name="name"
        :value="value"
        :checked="isChecked"
        :disabled="disabled"
        @change="onChange"
    />
    <span class="base-radio-indicator" aria-hidden="true" />
    <span v-if="$slots.default" class="base-radio-label">
      <slot />
    </span>
  </label>
</template>

<style scoped>
.base-radio {
  display: inline-flex;
  align-items: center;
  gap: 10px;
  cursor: pointer;
  user-select: none;
  color: var(--color-surface-accent);
}

.base-radio.is-disabled {
  opacity: 0.45;
  cursor: not-allowed;
}

.base-radio-input {
  position: absolute;
  opacity: 0;
  width: 0;
  height: 0;
  pointer-events: none;
}

.base-radio-indicator {
  position: relative;
  flex-shrink: 0;
  width: 28px;
  height: 28px;
  border-radius: 50%;
  border: 2px solid var(--color-border-default, rgba(255, 255, 255, 0.35));
  background: transparent;
  transition: border-color 0.15s ease, background-color 0.15s ease;
}

.base-radio.is-checked .base-radio-indicator {
  border-color: var(--color-surface-accent, #3b82f6);
  background-color: var(--color-surface-accent, #3b82f6);
}

.base-radio.is-checked .base-radio-indicator::after {
  content: '';
  position: absolute;
  top: 50%;
  left: 50%;
  width: 14px;
  height: 14px;
  border-radius: 50%;
  background: #ffffff;
  transform: translate(-50%, -50%);
}

.base-radio:not(.is-disabled):hover .base-radio-indicator {
  border-color: var(--color-border-secondary, #7C7979);
}

.base-radio-input:focus-visible + .base-radio-indicator {
  outline: 2px solid var(--color-surface-accent, #3b82f6);
  outline-offset: 2px;
}

.base-radio-label {
  font-weight: 400;
  font-size: var(--font-size-body-medium);
  line-height: 1.4;
  color: var(--color-text-default);
}
</style>