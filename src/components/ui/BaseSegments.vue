<script setup lang="ts">
import BaseBadge from '@/components/ui/BaseBadge.vue'

interface SegmentItem {
  value: string | number
  label: string
  badge?: number | string
}

interface Props {
  modelValue: string | number
  items: SegmentItem[]
}

const props = defineProps<Props>()

const emit = defineEmits<{
  (e: 'update:modelValue', value: string | number): void
  (e: 'change', value: string | number): void
}>()

const selectSegment = (value: string | number) => {
  if (props.modelValue !== value) {
    emit('update:modelValue', value)
    emit('change', value)
  }
}
</script>

<template>
  <div class="base-segments">
    <button
        v-for="item in items"
        :key="item.value"
        type="button"
        class="segment-button"
        :class="{ 'is-active': modelValue === item.value }"
        @click="selectSegment(item.value)"
    >
      <span class="segment-label">{{ item.label }}</span>

      <!-- Используем готовый компонент BaseBadge -->
      <BaseBadge
          v-if="item.badge !== undefined"
          :variant="modelValue === item.value ? 'default' : 'default'"
          size="sm"
      >
        {{ item.badge }}
      </BaseBadge>
    </button>
  </div>
</template>

<style scoped>
.base-segments {
  display: inline-flex;
  align-items: center;
  background-color: var(--color-surface-soft, rgba(255, 255, 255, 0.04));
  padding: 4px;
  border-radius: var(--radius-default, 8px);
  box-sizing: border-box;
  width: min-content;
}

.segment-button {
  display: flex;
  align-items: center;
  justify-content: center;
  gap: 6px; /* Зазор между текстом и бейджем по макету */
  height: 40px;
  padding: 8px 12px;
  background: transparent;
  border: none;
  border-radius: calc(var(--radius-default, 8px) - 2px);
  color: var(--color-text-default);
  font-size: var(--font-size-body-medium);
  font-family: inherit;
  font-weight: 400;
  cursor: pointer;
  user-select: none;
  white-space: nowrap;
  transition: all 0.15s ease;
}

.segment-button:hover:not(.is-active) {
  color: var(--color-text-default);
  background-color: var(--color-surface-medium);
}

.segment-button.is-active {
  background-color: var(--color-surface-strong);
  color: var(--color-text-primary);
  font-weight: 500;
}
</style>