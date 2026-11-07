<script setup lang="ts">
import { ref } from 'vue'
import BaseButton from '../ui/BaseButton.vue'

const totalGames = ref(22)
const activeDownloads = ref(1)

const openAddGameModal = () => {
  console.log('Открытие модалки добавления игры')
}
</script>

<template>
  <aside class="sidebar">
    <!-- Блок 1: Логотип и Название -->
    <div class="sidebar-header">
      <div class="logo-box">
        <img class="logo-icon" src="../../../src/assets/logos/Storm%20Launcher%20Extended.svg" />
      </div>
    </div>

    <!-- Блок 2: Навигация -->
    <nav class="sidebar-nav">
      <router-link to="/library" class="nav-item" active-class="active">
        <div class="nav-content">
          <svg class="nav-icon" viewBox="0 0 20 20" fill="none">
            <rect x="3" y="3" width="6" height="6" rx="1.5" stroke="currentColor" stroke-width="1.5"/>
            <rect x="11" y="3" width="6" height="6" rx="1.5" stroke="currentColor" stroke-width="1.5"/>
            <rect x="3" y="11" width="6" height="6" rx="1.5" stroke="currentColor" stroke-width="1.5"/>
            <rect x="11" y="11" width="6" height="6" rx="1.5" stroke="currentColor" stroke-width="1.5"/>
          </svg>
          <span class="nav-label">Библиотека</span>
        </div>
        <span v-if="totalGames > 0" class="badge secondary-badge">{{ totalGames }}</span>
      </router-link>

      <router-link to="/downloads" class="nav-item" active-class="active">
        <div class="nav-content">
          <svg class="nav-icon" viewBox="0 0 20 20" fill="none">
            <path d="M10 3V13M10 13L6 9M10 13L14 9" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round"/>
            <path d="M3 16H17" stroke="currentColor" stroke-width="1.5" stroke-linecap="round"/>
          </svg>
          <span class="nav-label">Загрузки</span>
        </div>
        <span v-if="activeDownloads > 0" class="badge active-badge">{{ activeDownloads }}</span>
      </router-link>

      <router-link to="/settings" class="nav-item" active-class="active">
        <div class="nav-content">
          <svg class="nav-icon" viewBox="0 0 20 20" fill="none">
            <circle cx="10" cy="10" r="3" stroke="currentColor" stroke-width="1.5"/>
            <path d="M10 2V4M10 16V18M18 10H16M4 10H2M15.6569 4.34315L14.2426 5.75736M5.75736 14.2426L4.34315 15.6569M15.6569 15.6569L14.2426 14.2426M5.75736 5.75736L4.34315 4.34315" stroke="currentColor" stroke-width="1.5" stroke-linecap="round"/>
          </svg>
          <span class="nav-label">Настройки</span>
        </div>
      </router-link>
    </nav>

    <!-- Блок 3: Нижний футер (Кнопки и Версия) -->
    <div class="sidebar-footer">
      <!-- Активная кнопка с иконкой Plus -->
      <BaseButton
          variant="primary"
          size="lg"
          icon-name="Plus"
          @click="openAddGameModal"
      >
        Добавить игру
      </BaseButton>

      <!-- Демонстрационная задизейбленная кнопка -->
      <BaseButton
          variant="primary"
          size="lg"
          disabled
      >
        Недоступно
      </BaseButton>

      <div class="app-version">
        Версия: 0.0.1 (закрытая альфа)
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
  background-color: rgba(13, 15, 18, 0.4);
  backdrop-filter: blur(20px);
  -webkit-backdrop-filter: blur(20px);
  border-right: 1px solid rgba(255, 255, 255, 0.05);
  padding: 20px 16px;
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

.brand-info {
  display: flex;
  flex-direction: column;
  line-height: 1.1;
}

.brand-title {
  font-size: 18px;
  font-weight: 700;
  color: var(--color-text-default);
  letter-spacing: .5px;
}

.brand-subtitle {
  font-size: 12px;
  font-weight: 400;
  color: var(--color-text-secondary);
}

/* Навигация */
.sidebar-nav {
  display: flex;
  flex-direction: column;
  gap: 6px;
  flex: 1;
}

.nav-item {
  display: flex;
  align-items: center;
  justify-content: space-between;
  padding: 10px 12px;
  border-radius: 8px;
  color: var(--color-text-secondary);
  text-decoration: none;
  font-size: 18px;
  font-weight: 400;
  transition: all 0.15s ease;
}

.nav-content {
  display: flex;
  align-items: center;
  gap: 12px;
}

.nav-icon {
  width: 18px;
  height: 18px;
  transition: color 0.15s ease;
}

.nav-item:hover {
  color: var(--color-text-default);
  background-color: var(--color-shape-default);
}

.nav-item.active {
  color: var(--color-text-default);
  background-color: rgba(255, 255, 255, 0.06);
}

/* Бейджи */
.badge {
  font-size: 11px;
  font-weight: 600;
  padding: 2px 7px;
  border-radius: 10px;
}

.secondary-badge {
  background-color:  rgba(255, 255, 255, 0.12);
  color: var(--color-text-secondary);
}

.active-badge {
  background-color: rgba(255, 255, 255, 0.12);
  color: var(--color-text-inverse);
}

/* Футер */
.sidebar-footer {
  display: flex;
  flex-direction: column;
  gap: 12px;
  padding-top: 16px;
}

.app-version {
  font-size: 14px;
  color: var(--color-text-secondary);
  padding-left: 4px;
  margin-top: 4px;
  text-align: center;
}
</style>