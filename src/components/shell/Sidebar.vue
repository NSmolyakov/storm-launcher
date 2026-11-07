<script setup lang="ts">
import { ref } from 'vue'

// Временный mock счетчиков (в будущем подтянем из Store / Pinia)
const totalGames = ref(22)
const activeDownloads = ref(1)

const isAddGameModalOpen = ref(false)

const openAddGameModal = () => {
  // Вызов модалки добавления игры
  isAddGameModalOpen.value = true
}
</script>

<template>
  <aside class="sidebar">
    <!-- Блок 1: Логотип и Название -->
    <div class="sidebar-header">
      <div class="logo-box">
        <svg class="logo-icon" viewBox="0 0 24 24" fill="none" xmlns="http://www.w3.org/2000/svg">
          <path d="M13 2L3 14H12L11 22L21 10H12L13 2Z" fill="currentColor" stroke="currentColor" stroke-width="1.5" stroke-linejoin="round"/>
        </svg>
      </div>
      <div class="brand-info">
        <span class="brand-title">Storm</span>
        <span class="brand-subtitle">Launcher</span>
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

    <!-- Блок 3: Нижний футер (Кнопка + Версия) -->
    <div class="sidebar-footer">
      <button class="add-game-btn" @click="openAddGameModal">
        <svg width="14" height="14" viewBox="0 0 14 14" fill="none">
          <path d="M7 1V13M1 7H13" stroke="currentColor" stroke-width="2" stroke-linecap="round"/>
        </svg>
        <span>Добавить игру</span>
      </button>

      <div class="app-version">
        Версия: 0.0.1 (закрытая альфа)
      </div>
    </div>
  </aside>
</template>

<style scoped>
.sidebar {
  width: 240px;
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
  width: 36px;
  height: 36px;
  display: flex;
  align-items: center;
  justify-content: center;
  color: var(--color-text-default);
}

.logo-icon {
  width: 28px;
  height: 28px;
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
  letter-spacing: 0.5px;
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
  font-size: 14px;
  font-weight: 500;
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

.nav-item.active .nav-icon {
  color: var(--color-text-primary);
}

/* Бейджи */
.badge {
  font-size: 11px;
  font-weight: 600;
  padding: 2px 7px;
  border-radius: 10px;
}

.secondary-badge {
  background-color: var(--color-shape-secondary);
  color: var(--color-text-secondary);
}

.active-badge {
  background-color: var(--color-frame-accent);
  color: var(--color-text-inverse);
}

/* Футер */
.sidebar-footer {
  display: flex;
  flex-direction: column;
  gap: 16px;
  padding-top: 16px;
}

.add-game-btn {
  width: 100%;
  height: 40px;
  display: flex;
  align-items: center;
  justify-content: center;
  gap: 8px;
  background-color: var(--color-frame-accent);
  color: var(--color-text-inverse);
  border: none;
  border-radius: 8px;
  font-family: inherit;
  font-size: 13px;
  font-weight: 600;
  cursor: pointer;
  transition: background-color 0.15s ease, transform 0.1s ease;
}

.add-game-btn:hover {
  background-color: var(--color-frame-accent-hover);
}

.add-game-btn:active {
  transform: scale(0.98);
}

.app-version {
  font-size: 11px;
  color: var(--color-text-secondary);
  opacity: 0.6;
  padding-left: 4px;
}
</style>