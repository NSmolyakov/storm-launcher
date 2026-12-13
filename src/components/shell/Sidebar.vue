<script setup lang="ts">
import { ref } from 'vue'
import BaseButton from '../ui/BaseButton.vue'
import NavItem from "./NavItem.vue";
import { useDownloads } from '@/composables/useDownloads'

const totalGames = ref(22)
const { totalDownloadsCount } = useDownloads()

const emit = defineEmits<{
  (e: 'open-add-game'): void
}>()

</script>

<template>
  <aside class="sidebar">
    <!-- Блок 1: Логотип и Название -->
    <div class="sidebar-header">
      <div class="logo-box">
        <router-link to="/library">
        <img class="logo-icon" src="../../assets/logos/storm-launcher-extended.svg" alt="Storm Launcher" />
        </router-link>
      </div>
    </div>

    <!-- Блок 2: Навигация -->
    <nav class="sidebar-nav">
      <NavItem
          to="/library"
          label="Библиотека"
          icon-name="Library"
          :badge-count="totalGames"
      />
      <NavItem
          to="/downloads"
          label="Загрузки"
          icon-name="Download"
          :badge-count="totalDownloadsCount > 0 ? totalDownloadsCount : undefined"
      />
      <NavItem
          to="/settings"
          label="Настройки"
          icon-name="Settings"
      />
    </nav>

    <!-- Блок 3: Нижний футер (Кнопки и Версия) -->
    <div class="sidebar-footer">
      <!-- Активная кнопка с иконкой Plus -->
      <BaseButton
          variant="primary"
          size="lg"
          icon-name="Plus"
          @click="emit('open-add-game')"
      >
        Добавить игру
      </BaseButton>
      <div class="app-version">
        Версия: 0.1 (закрытая альфа)
      </div>
    </div>
  </aside>
</template>

<style scoped>
.sidebar {
  width: 300px;
  height: 100%;
  display: flex;
  flex-direction: column;
  background-color: var(--color-surface-medium);
  backdrop-filter: blur(20px);
  -webkit-backdrop-filter: blur(20px);
  border-right: 1px solid rgba(255, 255, 255, 0.05);
  padding: 32px 20px;
  user-select: none;
  flex-shrink: 0;
}

/* Брендинг */
.sidebar-header {
  display: flex;
  align-items: center;
  gap: 12px;
  padding: 0 8px 24px 8px;
}

.logo-box {
  display: flex;
  align-items: center;
  justify-content: center;
}


/* Навигация */
.sidebar-nav {
  display: flex;
  flex-direction: column;
  flex: 1;
}

/* Футер */
.sidebar-footer {
  display: flex;
  flex-direction: column;
  gap: 12px;
  padding-top: 16px;
}

.app-version {
  font-size: var(--font-size-caption);
  line-height: var(--line-height-caption);
  color: var(--color-text-secondary);
  padding-left: 4px;
  margin-top: 4px;
  text-align: center;
}
</style>