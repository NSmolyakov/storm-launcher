<script setup lang="ts">
import BaseBadge from '../ui/BaseBadge.vue'

withDefaults(
    defineProps<{
      to?: string
      label: string
      iconName?: string
      badgeCount?: number | string
      badgeVariant?: 'default' | 'accent' | 'soft'
      active?: boolean
    }>(),
    {
      to: '',
      label: '',
      iconName: undefined,
      badgeCount: undefined,
      badgeVariant: 'default',
      active: false
    }
)

const getIconUrl = (name: string) => {
  return new URL(`../../assets/icons/stylized/${name}-Stylized.svg`, import.meta.url).href
}
</script>

<template>
  <component
      :is="to ? 'router-link' : 'div'"
      :to="to || undefined"
      class="nav-item"
      :class="{ active }"
      active-class="active"
  >
    <!-- Левая часть: Иконка + Заголовок -->
    <div class="nav-content">
      <span v-if="iconName" class="nav-icon">
        <img :src="getIconUrl(iconName)" alt="" />
      </span>
      <span class="nav-label text-body-medium">{{ label }}</span>
    </div>

    <!-- Правая часть: Вложенный Badge (если передан count) -->
    <BaseBadge
        v-if="badgeCount !== undefined && badgeCount !== null && badgeCount !== ''"
        :variant="badgeVariant"
    >
      {{ badgeCount }}
    </BaseBadge>
  </component>
</template>


<style scoped>
.nav-item {
  display: flex;
  align-items: center;
  justify-content: space-between;
  height: 44px;
  padding: 0 12px;
  border-radius: var(--radius-default);
  color: var(--color-text-secondary);
  text-decoration: none;
  cursor: pointer;
  user-select: none;
  transition: background-color 0.15s ease, color 0.15s ease;
}

.nav-content {
  display: flex;
  align-items: center;
  gap: 12px;
}

.nav-icon {
  display: flex;
  align-items: center;
  justify-content: center;
  width: 20px;
  height: 20px;
}

.nav-icon img {
  width: 100%;
  height: 100%;
  object-fit: contain;
}

.nav-label {
  color: inherit;
}

/* --- Состояния (States) --- */

/* Hover */
.nav-item:hover {
  background-color: var(--color-surface-soft);
  color: var(--color-text-default);
}

/* Active (подложка --color-surface-medium) */
.nav-item.active {
  background-color: var(--color-surface-medium);
  color: var(--color-text-default);
}
</style>