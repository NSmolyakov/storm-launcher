<script setup lang="ts">
import { computed } from 'vue'
import BaseButton from '@/components/ui/BaseButton.vue'
import downloadIcon from '@/assets/icons/neutrals/Download-Neutral.svg'
import { formatOptionalMeta } from '@/types/compatibility'
import type { RemoteCompatibilityLayer } from '@/types/compatibility'

const props = withDefaults(
  defineProps<{
    release: RemoteCompatibilityLayer
    installed?: boolean
    downloading?: boolean
  }>(),
  {
    installed: false,
    downloading: false,
  }
)

const emit = defineEmits<{
  (e: 'download', release: RemoteCompatibilityLayer): void
}>()

const metaLine = computed(() =>
  formatOptionalMeta([props.release.dateLabel, props.release.sizeLabel])
)

const handleDownload = () => {
  if (props.installed || props.downloading) return
  emit('download', props.release)
}
</script>

<template>
  <div class="compatibility-layer-downloader">
    <div class="card-meta">
      <h3 class="item-title">{{ release.name }}</h3>
      <span v-if="metaLine" class="item-details">{{ metaLine }}</span>
    </div>

    <div class="card-right">
      <span v-if="installed" class="status-badge is-installed">
        Установлено
      </span>

      <BaseButton
        v-else
        variant="secondary"
        size="md"
        :disabled="downloading"
        @click="handleDownload"
      >
        <template #icon>
          <img class="download-btn-icon" :src="downloadIcon" alt="Скачать" />
        </template>
        {{ downloading ? 'Загружается' : 'Скачать' }}
      </BaseButton>
    </div>
  </div>
</template>

<style scoped>
.compatibility-layer-downloader {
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
  transition: background-color 0.2s ease;
  box-sizing: border-box;
}

.compatibility-layer-downloader:hover {
  background: var(--color-surface-medium);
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

.status-badge {
  display: inline-flex;
  align-items: center;
  padding: 5px 12px;
  border-radius: var(--radius-default);
  font-size: var(--font-size-caption);
  line-height: var(--line-height-caption);
  white-space: nowrap;
}

.status-badge.is-installed {
  background: rgba(255, 255, 255, 0.08);
  color: var(--color-text-default);
}

.download-btn-icon {
  width: 24px;
  height: 24px;
  object-fit: contain;
}
</style>
