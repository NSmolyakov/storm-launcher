<script setup lang="ts">
import { computed } from 'vue'
import BaseRadio from '@/components/ui/BaseRadio.vue'
import steamLogo from '@/assets/logos/Steam.svg'
import heroicLogo from '@/assets/logos/Heroic.svg'
import stormLogo from '@/assets/logos/Storm.svg'
import basketIcon from '@/assets/icons/stylized/Basket-Stylized.svg'
import { formatOptionalMeta } from '@/types/compatibility'
import type { CompatibilityLayer, CompatibilityLayerSource } from '@/types/compatibility'

const props = withDefaults(
  defineProps<{
    layer: CompatibilityLayer
    selected?: boolean
    isDefault?: boolean
    removing?: boolean
  }>(),
  {
    selected: false,
    isDefault: false,
    removing: false,
  }
)

const emit = defineEmits<{
  (e: 'select', layerId: string): void
  (e: 'remove', layer: CompatibilityLayer): void
}>()

function sourceLabel(source: CompatibilityLayerSource): string {
  switch (source) {
    case 'storm':
      return 'Storm'
    case 'steam':
      return 'Steam'
    case 'heroic':
      return 'Heroic'
    case 'system':
      return 'Система'
  }
}

function sourceLogo(source: CompatibilityLayerSource): string {
  switch (source) {
    case 'steam':
      return steamLogo
    case 'heroic':
      return heroicLogo
    case 'storm':
    case 'system':
      return stormLogo
  }
}

const isActive = computed(() => props.selected || props.isDefault)

const metaLine = computed(() => {
  const launcher = sourceLabel(props.layer.source)
  const date = props.layer.dateLabel
  const size = props.layer.sizeLabel

  if (date || size) {
    return formatOptionalMeta([launcher, date, size])
  }

  const rawInfo = (props.layer.info ?? '').trim()
  if (!rawInfo || rawInfo === '—') {
    return launcher
  }

  // Split fallback `info` to avoid empty `|` separators or duplicate launcher label
  const infoParts = rawInfo
    .split('|')
    .map((part) => part.trim())
    .filter((part) => {
      if (!part || part === '—') return false
      const lower = part.toLowerCase()
      return lower !== launcher.toLowerCase() && lower !== 'storm launcher'
    })

  return formatOptionalMeta([launcher, ...infoParts])
})

const handleSelect = () => {
  emit('select', props.layer.id)
}

const handleRemove = (event: MouseEvent) => {
  event.stopPropagation()
  if (!props.layer.removable || props.removing) return
  emit('remove', props.layer)
}
</script>

<template>
  <div
    class="compatibility-layer-card"
    :class="{ 'is-selected': isActive }"
    @click="handleSelect"
  >
    <div class="card-left">
      <div class="radio-wrap" @click.stop="handleSelect">
        <BaseRadio
          :model-value="isActive ? layer.id : ''"
          :value="layer.id"
          name="default-compatibility-layer"
          @update:model-value="handleSelect"
        />
      </div>

      <span class="source-icon" :title="sourceLabel(layer.source)">
        <img :src="sourceLogo(layer.source)" :alt="sourceLabel(layer.source)" />
      </span>

      <div class="card-meta">
        <h3 class="item-title">{{ layer.name }}</h3>
        <span v-if="metaLine" class="item-details">{{ metaLine }}</span>
      </div>
    </div>

    <div class="card-right">
      <span v-if="isDefault" class="default-badge">По умолчанию</span>

      <button
        v-if="layer.removable"
        type="button"
        class="action-icon-btn"
        title="Удалить слой совместимости"
        aria-label="Удалить слой совместимости"
        :disabled="removing"
        @click="handleRemove"
      >
        <img class="action-icon" :src="basketIcon" alt="" />
      </button>
    </div>
  </div>
</template>

<style scoped>
.compatibility-layer-card {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 16px;
  width: 100%;
  min-height: 76px;
  padding: 14px 16px;
  background: var(--color-surface-soft);
  border: 1px solid transparent;
  border-radius: var(--radius-default);
  cursor: pointer;
  transition: background-color 0.2s ease, border-color 0.2s ease;
  box-sizing: border-box;
}

.compatibility-layer-card:hover {
  background: var(--color-surface-medium);
}

.compatibility-layer-card.is-selected {
  border-color: var(--color-border-default);
  background: var(--color-surface-medium);
}

.card-left {
  display: flex;
  align-items: center;
  gap: 14px;
  min-width: 0;
  flex: 1;
}

.radio-wrap {
  display: inline-flex;
  align-items: center;
  justify-content: center;
  flex-shrink: 0;
}

.radio-wrap :deep(.base-radio-indicator) {
  width: 22px;
  height: 22px;
}

.radio-wrap :deep(.base-radio.is-checked .base-radio-indicator::after) {
  width: 10px;
  height: 10px;
}

.source-icon {
  width: 30px;
  height: 30px;
  display: inline-flex;
  align-items: center;
  justify-content: center;
  flex-shrink: 0;
}

.source-icon img {
  width: 26px;
  height: 26px;
  object-fit: contain;
}

.card-meta {
  display: flex;
  flex-direction: column;
  gap: 4px;
  min-width: 0;
  flex: 1;
}

.item-title {
  font-size: var(--font-size-body-large);
  line-height: var(--line-height-body-large);
  color: var(--color-text-default);
  white-space: nowrap;
  overflow: hidden;
  text-overflow: ellipsis;
}

.item-details {
  font-size: var(--font-size-caption);
  line-height: var(--line-height-caption);
  color: var(--color-text-secondary);
  white-space: nowrap;
  overflow: hidden;
  text-overflow: ellipsis;
}

.card-right {
  display: flex;
  align-items: center;
  gap: 12px;
  flex-shrink: 0;
}

.default-badge {
  display: inline-flex;
  align-items: center;
  padding: 5px 12px;
  border-radius: var(--radius-default);
  background: var(--color-surface-strong);
  color: var(--color-text-default);
  font-size: var(--font-size-caption);
  line-height: var(--line-height-caption);
  white-space: nowrap;
}

.status-badge {
  display: inline-flex;
  align-items: center;
  padding: 5px 12px;
  border-radius: var(--radius-default);
  font-size: var(--font-size-caption);
  line-height: var(--line-height-caption);
  white-space: nowrap;
}

.action-icon-btn {
  width: 32px;
  height: 32px;
  display: inline-flex;
  align-items: center;
  justify-content: center;
  flex-shrink: 0;
  background: transparent;
  border: none;
  color: var(--color-text-default);
  cursor: pointer;
  padding: 4px;
  border-radius: var(--radius-default);
  transition: opacity 0.2s ease, background-color 0.2s ease;
}

.action-icon-btn:hover:not(:disabled) {
  background: rgba(255, 255, 255, 0.12);
}

.action-icon-btn:disabled {
  opacity: 0.45;
  cursor: not-allowed;
}

.action-icon {
  width: 20px;
  height: 20px;
  object-fit: contain;
  opacity: 0.9;
}

.compatibility-layer-card.is-selected .action-icon {
  opacity: 1;
}
</style>
