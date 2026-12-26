<script setup lang="ts">
withDefaults(
  defineProps<{
    title?: string
    description?: string
  }>(),
  {
    title: undefined,
    description: undefined,
  }
)
</script>

<template>
  <div class="base-empty-state">
    <div v-if="$slots.illustration" class="base-empty-state__illustration">
      <slot name="illustration" />
    </div>

    <div
      v-if="$slots.title || title || $slots.description || description"
      class="base-empty-state__content"
    >
      <h3 v-if="$slots.title || title" class="base-empty-state__title">
        <slot name="title">{{ title }}</slot>
      </h3>

      <p v-if="$slots.description || description" class="base-empty-state__description">
        <slot name="description">{{ description }}</slot>
      </p>
    </div>

    <div v-if="$slots.action" class="base-empty-state__action">
      <slot name="action" />
    </div>
  </div>
</template>

<style scoped>
.base-empty-state {
  flex: 1;
  display: flex;
  flex-direction: column;
  align-items: center;
  justify-content: center;
  text-align: center;
  width: 100%;
  min-height: 0;
  padding: 24px 0;
  gap: 24px;
  user-select: none;
}

.base-empty-state__illustration {
  display: flex;
  align-items: center;
  justify-content: center;
  width: 232px;
  height: 174px;
  color: var(--color-text-default);
}

.base-empty-state__icon :deep(img),
.base-empty-state__icon :deep(svg) {
  width: 100%;
  height: 100%;
  object-fit: contain;
  display: block;
}

.base-empty-state__content {
  display: flex;
  flex-direction: column;
  align-items: center;
  gap: 12px;
  width: 360px;
}

.base-empty-state__title {
  font-size: var(--font-size-h3);
  line-height: var(--line-height-h3);
  font-weight: 400;
  color: var(--color-text-default);
  width: 100%;
}

.base-empty-state__description {
  font-size: var(--font-size-body-small);
  line-height: var(--line-height-body-small);
  font-weight: 400;
  color: var(--color-text-secondary);
  white-space: pre-line;
  width: 100%;
}

.base-empty-state__action {
  width: 100%;
  display: flex;
  align-items: center;
  justify-content: center;
}
</style>
