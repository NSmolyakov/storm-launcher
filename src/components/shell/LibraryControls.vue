<script setup lang="ts">
import BaseDropDown from '@/components/ui/BaseDropDown.vue'
import BaseCheckbox from '@/components/ui/BaseCheckbox.vue'
import type { DropdownOption } from '@/types/dropdown'

interface Props {
  sortBy?: string
  sortOptions?: DropdownOption[]
  pinFavoritesTop?: boolean
}

const props = withDefaults(defineProps<Props>(), {
  sortBy: 'name',
  sortOptions: () => [],
  pinFavoritesTop: false,
})

const emit = defineEmits<{
  'update:sortBy': [value: string]
  'update:pinFavoritesTop': [value: boolean]
}>()

function handleSortChange(value: string) {
  emit('update:sortBy', value)
}

function handlePinFavoritesChange(value: boolean) {
  emit('update:pinFavoritesTop', value)
}
</script>

<template>
  <div class="action-buttons-group">
    <button type="button" class="action-btn">
      <img src="@/assets/icons/stylized/Filters-Stylized.svg" alt="Фильтры" />
      Фильтры
    </button>

    <BaseDropDown
        :model-value="props.sortBy"
        :options="props.sortOptions"
        align="right"
        class="header-dropdown"
        @update:model-value="handleSortChange"
    >
      <template #trigger>
        <img src="@/assets/icons/stylized/Sort-Stylized.svg" alt="Сортировка" />
        <span>Сортировка</span>
      </template>
    </BaseDropDown>

    <BaseDropDown
        align="right"
        :close-on-select="false"
        class="header-dropdown"
    >
      <template #trigger>
        <img src="@/assets/icons/stylized/Edit-Stylized.svg" alt="Персонализация" />
        <span>Персонализация</span>
      </template>

      <template #menu>
        <div class="personalize-menu">
          <BaseCheckbox
              :model-value="props.pinFavoritesTop"
              label="Разместить избранное сверху"
              @update:model-value="handlePinFavoritesChange"
          />
        </div>
      </template>
    </BaseDropDown>
  </div>
</template>

<style>
.action-buttons-group {
  display: flex;
  align-items: center;
  background-color: var(--color-surface-soft);
  height: 48px;
  border-radius: var(--radius-default);
}

.action-btn {
  display: flex;
  align-items: center;
  gap: 6px;
  background: transparent;
  color: var(--color-text-default);
  padding: 0 12px;
  height: 100%;
  font-size: var(--font-size-body-medium);
  cursor: pointer;
  transition: all 0.15s ease;
  border: none;
}

.action-btn:hover {
  background-color: var(--color-surface-soft);
  color: var(--color-text-default);
  border-radius: var(--radius-default);
}

.header-dropdown {
  height: 100%;
}

.header-dropdown .trigger-caret {
  display: none;
}

.header-dropdown .dropdown-trigger {
  height: 100%;
  gap: 6px;
  padding: 0 12px;
  border-radius: var(--radius-default);
  font-size: var(--font-size-body-medium);
  border: none;
}

.header-dropdown .dropdown-trigger:hover:not(:disabled) {
  background-color: var(--color-surface-soft);
  color: var(--color-text-default);
  border: none;
}

.header-dropdown.is-open .dropdown-trigger {
  background-color: var(--color-surface-medium);
  color: var(--color-text-primary);
  border: none;
}

.personalize-menu {
  padding: 6px 10px;
  color: var(--color-text-default);
  font-size: 13px;
}
</style>