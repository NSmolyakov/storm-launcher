<script setup lang="ts">
import { computed } from 'vue'
import BaseDrawer from '@/components/ui/BaseDrawer.vue'
import BaseSegments from '@/components/ui/BaseSegments.vue'
import BaseCheckbox from '@/components/ui/BaseCheckbox.vue'
import { useLibraryPersonalization } from '@/composables/library'
import type { CardSizeMode } from '@/types/library'

const { isPersonalizationDrawerOpen, personalizationSettings } =
    useLibraryPersonalization()

const cardSizeItems: Array<{ label: string; value: CardSizeMode }> = [
  { label: 'Базовый', value: 'default' },
  { label: 'Увеличенный', value: 'large' },
]

const cardSizeValue = computed({
  get: () => personalizationSettings.value.cardSize,
  set: (val: CardSizeMode) => {
    personalizationSettings.value = {
      ...personalizationSettings.value,
      cardSize: val,
    }
  },
})

function updateBooleanSetting(
    key: 'showLauncherMarks' | 'showFavoriteMarks' | 'showPlayOnHover',
    checked: boolean
) {
  personalizationSettings.value = {
    ...personalizationSettings.value,
    [key]: checked,
  }
}
</script>

<template>
  <BaseDrawer
      v-model:open="isPersonalizationDrawerOpen"
      title="Персонализация"
  >
    <div class="personalization-drawer-body">
      <section class="personalization-section">
        <p class="personalization-section-title">Размер карточек</p>
        <BaseSegments
            v-model="cardSizeValue"
            :items="cardSizeItems"
        />
      </section>

      <section class="personalization-section">
        <div class="personalization-group">
          <BaseCheckbox
              :model-value="personalizationSettings.showLauncherMarks"
              @update:model-value="
              (val: boolean) => updateBooleanSetting('showLauncherMarks', val)
            "
          >
            Метки игр из сторонних лаунчеров
          </BaseCheckbox>

          <BaseCheckbox
              :model-value="personalizationSettings.showFavoriteMarks"
              @update:model-value="
              (val: boolean) => updateBooleanSetting('showFavoriteMarks', val)
            "
          >
            Метки избранного
          </BaseCheckbox>

          <BaseCheckbox
              :model-value="personalizationSettings.showPlayOnHover"
              @update:model-value="
              (val: boolean) => updateBooleanSetting('showPlayOnHover', val)
            "
          >
            Кнопка играть при наведении
          </BaseCheckbox>
        </div>
      </section>
    </div>
  </BaseDrawer>
</template>

<style scoped>
.personalization-drawer-body {
  display: flex;
  flex-direction: column;
  gap: 36px;
  padding-top: 12px;
}

.personalization-section {
  display: flex;
  flex-direction: column;
  gap: 12px;
}

.personalization-section-title {
  margin: 0;
  font-size: var(--font-size-body-large);
  font-weight: 500;
  line-height: 1.4;
  color: var(--color-text-default, rgba(255, 255, 255, 0.72));
}

.personalization-group {
  display: flex;
  flex-direction: column;
  gap: 12px;
}
</style>