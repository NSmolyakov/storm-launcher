<script setup lang="ts">
import { computed } from 'vue'
import BaseDrawer from '@/components/ui/BaseDrawer.vue'
import BaseRadio from '@/components/ui/BaseRadio.vue'
import BaseCheckbox from '@/components/ui/BaseCheckbox.vue'
import BaseSegments from '@/components/ui/BaseSegments.vue'
import { useImportPreferences } from '@/composables/useImportPreferences'
import { useLibraryFilters } from '@/composables/library'
import type {
  GroupingMode,
  SortBy,
  GameSourceFilter,
} from '@/types/library'

const { isFiltersDrawerOpen, filterSettings } = useLibraryFilters()
const { importThirdPartyGames } = useImportPreferences()

const groupingOptions: Array<{ label: string; value: GroupingMode }> = [
  { label: 'Отделить избранное', value: 'separate-favorites' },
  { label: 'Одним списком', value: 'flat' },
]

const sortOptions: Array<{ label: string; value: SortBy }> = [
  { label: 'По алфавиту', value: 'title' },
  { label: 'По времени в игре', value: 'playtime' },
  { label: 'По дате добавления', value: 'added' },
]

const sourceItems: Array<{ key: GameSourceFilter; label: string }> = [
  { key: 'steam', label: 'Steam' },
  { key: 'epic', label: 'Epic Games' },
  { key: 'heroic', label: 'Heroic Games' },
]

const groupingValue = computed({
  get: () => filterSettings.value.grouping,
  set: (val: GroupingMode) => {
    filterSettings.value = { ...filterSettings.value, grouping: val }
  },
})

const sortValue = computed({
  get: () => filterSettings.value.sortBy,
  set: (val: SortBy) => {
    filterSettings.value = { ...filterSettings.value, sortBy: val }
  },
})

function toggleSource(key: GameSourceFilter, checked: boolean) {
  filterSettings.value = {
    ...filterSettings.value,
    sources: {
      ...filterSettings.value.sources,
      [key]: checked,
    },
  }
}
</script>

<template>
  <BaseDrawer v-model:open="isFiltersDrawerOpen" title="Фильтры и сортировка">
    <div class="filters-drawer-body">
      <section class="filter-section">
        <p class="filter-section-title">Группировка</p>
        <BaseSegments
            v-model="groupingValue"
            :items="groupingOptions"
        />
      </section>

      <section class="filter-section">
        <p class="filter-section-title">Сортировка</p>
        <div class="filter-group" role="radiogroup" aria-label="Сортировка">
          <BaseRadio
              v-for="item in sortOptions"
              :key="item.value"
              v-model="sortValue"
              name="library-sort"
              :value="item.value"
          >
            {{ item.label }}
          </BaseRadio>
        </div>
      </section>

      <section v-if="importThirdPartyGames" class="filter-section">
        <p class="filter-section-title">
          Отображать установленные игры из других магазинов
        </p>
        <div class="filter-group">
          <BaseCheckbox
              v-for="source in sourceItems"
              :key="source.key"
              :model-value="filterSettings.sources[source.key]"
              @update:model-value="(val: boolean) => toggleSource(source.key, val)"
          >
            {{ source.label }}
          </BaseCheckbox>
        </div>
      </section>
    </div>
  </BaseDrawer>
</template>

<style scoped>
.filters-drawer-body {
  display: flex;
  flex-direction: column;
  gap: 32px;
  padding-top: 12px;
}

.filter-section {
  display: flex;
  flex-direction: column;
  gap: 12px;
}

.filter-section-title {
  font-size: var(--font-size-body-large);
  color: var(--color-text-secondary);
}

.filter-group {
  display: flex;
  flex-direction: column;
  gap: 16px;
}
</style>