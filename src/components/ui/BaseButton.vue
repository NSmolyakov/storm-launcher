<script setup lang="ts">
withDefaults(
    defineProps<{
      variant?: 'primary' | 'secondary' | 'ghost'
      size?: 'sm' | 'md' | 'lg'
      iconPosition?: 'left' | 'right'
      disabled?: boolean
      loading?: boolean
      iconName?: string
      block?: boolean
    }>(),
    {
      variant: 'primary',
      size: 'md',
      iconPosition: 'left',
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
      `icon-${iconPosition}`,
      {
        'is-loading': loading,
        'is-disabled': disabled,
        'is-block': block
      }
    ]"
      :disabled="disabled || loading"
      :aria-busy="loading || undefined"
      @click="(e) => $emit('click', e)"
  >
    <span v-if="loading" class="btn-spinner" aria-hidden="true" />

    <span v-else-if="$slots.icon || iconName" class="btn-icon" aria-hidden="true">
      <slot name="icon">
        <img :src="getIconUrl(iconName!)" alt="" />
      </slot>
    </span>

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
  gap: 8px;
  max-width: 100%;
  font-family: inherit;
  font-weight: 400;
  white-space: nowrap;
  border-radius: var(--radius-accent, 8px);
  border: 1px solid transparent;
  cursor: pointer;
  user-select: none;
  text-decoration: none;
  position: relative;
  transition:
      background-color 0.15s ease,
      border-color 0.15s ease,
      color 0.15s ease,
      opacity 0.15s ease,
      transform 0.1s ease;
}

.base-button.icon-right {
  flex-direction: row-reverse;
}

/* Размеры */
.size-sm {
  height: 32px;
  padding: 0 12px;
  font-size: var(--font-size-body-small, 12px);
}

.size-md {
  height: 40px;
  padding: 0 16px;
  font-size: var(--font-size-body-medium, 14px);
}

.size-lg {
  height: 52px;
  padding: 0 20px;
  font-size: var(--font-size-body-large, 16px);
}

/* Primary: акцентный синий */
.variant-primary:not(:disabled):not(.is-disabled) {
  background-color: var(--color-surface-accent);
  color: var(--color-text-inverse);
}

.variant-primary:not(:disabled):not(.is-disabled):hover {
  background-color: var(--color-surface-accent-hover);
}

.variant-primary:not(:disabled):not(.is-disabled):active {
  transform: scale(0.97);
}

/* Secondary: тёмная кнопка под макет настроек/слоёв */
.variant-secondary:not(:disabled):not(.is-disabled) {
  background-color: var(--color-surface-soft);
  border-color: var(--color-border-secondary);
  color: var(--color-text-default);
}

.variant-secondary:not(:disabled):not(.is-disabled):hover {
  background-color: var(--color-surface-medium);
  border-color: var(--color-border-default);
}

.variant-secondary:not(:disabled):not(.is-disabled):active {
  transform: scale(0.98);
}

/* Ghost: лёгкое действие без рамки */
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

/* Disabled для всех вариантов */
.base-button:disabled,
.base-button.is-disabled {
  cursor: not-allowed;
  transform: none;
  pointer-events: none;
}

.variant-primary:disabled,
.variant-primary.is-disabled {
  background-color: var(--color-surface-disabled);
  color: var(--color-text-inverse);
  opacity: 0.65;
}

.variant-secondary:disabled,
.variant-secondary.is-disabled {
  background-color: var(--color-surface-soft);
  border-color: var(--color-border-secondary);
  color: var(--color-text-secondary);
  opacity: 0.55;
}

.variant-ghost:disabled,
.variant-ghost.is-disabled {
  background-color: transparent;
  color: var(--color-text-secondary);
  opacity: 0.4;
}

/* Иконка */
.btn-icon {
  display: inline-flex;
  align-items: center;
  justify-content: center;
  flex-shrink: 0;
  width: 18px;
  height: 18px;
}

.size-lg .btn-icon {
  width: 20px;
  height: 20px;
}

.btn-icon img {
  width: 100%;
  height: 100%;
  object-fit: contain;
}

.variant-primary .btn-icon img {
  filter: brightness(0) invert(1);
}

.variant-secondary .btn-icon img,
.variant-ghost .btn-icon img {
  filter: brightness(0) saturate(100%) invert(91%) sepia(10%) saturate(336%) hue-rotate(344deg) brightness(96%) contrast(91%);
}

.variant-secondary:disabled .btn-icon img,
.variant-secondary.is-disabled .btn-icon img,
.variant-ghost:disabled .btn-icon img,
.variant-ghost.is-disabled .btn-icon img {
  opacity: 0.6;
}

/* Текст */
.btn-text {
  min-width: 0;
  overflow: hidden;
  text-overflow: ellipsis;
}

/* На всю ширину */
.base-button.is-block {
  display: flex;
  width: 100%;
}

/* Спиннер */
.btn-spinner {
  flex-shrink: 0;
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