<script setup lang="ts">
withDefaults(
    defineProps<{
      variant?: 'primary' | 'ghost' | 'secondary'
      size?: 'sm' | 'md' | 'lg'
      disabled?: boolean
      loading?: boolean
      iconName?: string
      block?: boolean
    }>(),
    {
      variant: 'primary',
      size: 'md',
      disabled: false,
      loading: false,
      iconName: undefined,
      block: false
    }
)

defineEmits<{
  (e: 'click', event: MouseEvent): void
}>()

const getIconUrl = (name: string) => {
  return new URL(`../../assets/icons/neutrals/${name}-Neutral.svg`, import.meta.url).href
}
</script>

<template>
  <button
      type="button"
      class="base-button"
      :class="[
    `variant-${variant}`,
    `size-${size}`,
    {
      'is-loading': loading,
      'is-disabled': disabled,
      'is-block': block
    }
  ]"
      :disabled="disabled || loading"
      @click="(e) => $emit('click', e)"
  >
    <span v-if="($slots.icon || iconName) && !loading" class="btn-icon">
      <slot name="icon">
        <img :src="getIconUrl(iconName!)" alt="" />
      </slot>
    </span>

    <span v-if="loading" class="btn-spinner"></span>

    <span class="btn-text">
      <slot>Button</slot>
    </span>
  </button>
</template>

<style scoped>
.base-button {
  display: inline-flex;
  align-items: center;
  justify-content: center;
  gap: 6px;
  font-family: inherit;
  font-weight: 400;
  border-radius: var(--radius-accent);
  border: 1px solid transparent;
  cursor: pointer;
  user-select: none;
  transition: background-color 0.15s ease, transform 0.1s ease, border-color 0.15s ease;
  position: relative;
  text-decoration: none;
}

/* Размеры */
.size-sm {
  height: 32px;
  padding: 0 12px;
  font-size: var(--font-size-body-small);
}

.size-md {
  height: 40px;
  padding: 0 16px;
  font-size: var(--font-size-body-medium);
}

.size-lg {
  height: 52px;
  padding: 0 20px;
  font-size: var(--font-size-body-large);
  min-width: 260px;
}

/* Primary Вариант */
.variant-primary:not(:disabled):not(.is-disabled) {
  background-color: var(--color-surface-accent);
  color: var(--color-text-inverse);
}

.variant-primary:not(:disabled):not(.is-disabled):hover {
  background-color: var(--color-surface-accent-hover);
}

.variant-primary:not(:disabled):not(.is-disabled):active {
  transform: scale(0.96);
}

/* Ghost Вариант */
.variant-ghost:not(:disabled):not(.is-disabled) {
  background-color: transparent;
  color: var(--color-text-secondary);
}

.variant-ghost:not(:disabled):not(.is-disabled):hover {
  background-color: var(--color-surface-soft);
  color: var(--color-text-default);
}

.variant-ghost:not(:disabled):not(.is-disabled):active {
  transform: scale(0.98);
}

/* Secondary Вариант */
.variant-secondary:not(:disabled):not(.is-disabled) {
  background-color: var(--color-surface-soft);
  color: var(--color-text-inverse);
}

.variant-secondary:not(:disabled):not(.is-disabled):hover {
  background-color: var(--color-surface-medium);
  border-color: var(--color-border-secondary);
}

.variant-secondary:not(:disabled):not(.is-disabled):active {
  transform: scale(0.98);
}

/* Disabled Состояние */
.base-button:disabled,
.base-button.is-disabled {
  cursor: not-allowed;
  transform: none !important;
  pointer-events: none;
}

.variant-primary.is-disabled,
.variant-primary:disabled {
  background-color: var(--color-surface-disabled);
  color: rgba(255, 255, 255, 0.6);
}

.variant-primary.is-disabled .btn-icon img,
.variant-primary:disabled .btn-icon img {
  opacity: 0.6;
}

.variant-ghost.is-disabled,
.variant-ghost:disabled {
  opacity: 0.4;
}

/* Иконка */
.btn-icon {
  display: flex;
  align-items: center;
  justify-content: center;
  width: 24px;
  height: 24px;
}

.btn-icon img {
  width: 100%;
  height: 100%;
  object-fit: contain;
}

/* На всю ширину контейнера */
.base-button.is-block {
  display: flex;
  width: 100%;
  min-width: 0;
}

/* Спиннер при загрузке */
.btn-spinner {
  width: 16px;
  height: 16px;
  border: 2px solid currentColor;
  border-right-color: transparent;
  border-radius: 50%;
  animation: base-button-spin 0.65s linear infinite;
}

@keyframes base-button-spin {
  to {
    transform: rotate(360deg);
  }
}

</style>