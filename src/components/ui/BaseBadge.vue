<script setup lang="ts">
withDefaults(
    defineProps<{
      variant?: 'default' | 'accent' | 'soft'
    }>(),
    {
      variant: 'default'
    }
)
</script>

<template>
  <div class="base-badge" :class="[`variant-${variant}`]">
    <span class="badge-text text-body-small">
      <slot>0</slot>
    </span>
  </div>
</template>

<style scoped>
.base-badge {
  display: inline-flex;
  align-items: center;
  justify-content: center;
  height: 24px;
  min-width: 24px;
  padding: 0 6px;
  border-radius: 32px; /* Капсульная форма */
  user-select: none;
  white-space: nowrap;
  box-sizing: border-box;
}

/* Стили текста через наш новый токен */
.badge-text {
  font-family: inherit;
  font-weight: 400;
  line-height: var(--line-height-body-small);
  font-size: var(--font-size-body-small);
}

/* --- Варианты отображения --- */

/* Default */
.variant-default {
  background-color: rgba(255, 255, 255, 0.15);
  color: var(--color-text-inverse);
}

/* Accent (фирменный синий для активных счетчиков, например, загрузок) */
.variant-accent {
  background-color: var(--color-surface-accent);
  color: var(--color-text-inverse);
}

/* Soft (легкая подсветка) */
.variant-soft {
  background-color: rgba(255, 255, 255, 0.08);
  color: var(--color-text-secondary);
}
</style>