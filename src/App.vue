<script setup lang="ts">
import { ref } from 'vue'
import Sidebar from '@/components/shell/Sidebar.vue'
import HeadBar from '@/components/shell/HeadBar.vue'

const activeTab = ref<'all' | 'favorites' | 'installed'>('all')
const searchQuery = ref('')
</script>

<template>
  <div class="app-layout">
    <!-- Левый сайдбар -->
    <Sidebar />

    <!-- Основная рабочая область справа -->
    <div class="main-container">
      <!-- Верхняя панель (HeadBar) с поиском, табами и системными кнопками -->
      <HeadBar>
        <div class="headbar-library-controls">
          <!-- Поиск -->
          <div class="search-box">
            <svg class="search-icon" viewBox="0 0 20 20" fill="none">
              <path d="M9 17A8 8 0 1 0 9 1a8 8 0 0 0 0 16zM19 19l-4.35-4.35" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round"/>
            </svg>
            <input
                v-model="searchQuery"
                type="text"
                placeholder="Название игры, разработчик, издатель"
                class="search-input"
            />
          </div>

          <!-- Табы (Все / Избранное / Установлено) -->
          <div class="tabs">
            <button
                class="tab-btn"
                :class="{ active: activeTab === 'all' }"
                @click="activeTab = 'all'"
            >
              Все
            </button>
            <button
                class="tab-btn"
                :class="{ active: activeTab === 'favorites' }"
                @click="activeTab = 'favorites'"
            >
              Избранное
            </button>
            <button
                class="tab-btn"
                :class="{ active: activeTab === 'installed' }"
                @click="activeTab = 'installed'"
            >
              Установлено
            </button>
          </div>

          <!-- Кнопки действий (Фильтры, Сортировка, Персонализация) -->
          <div class="action-buttons-group">
            <button class="action-btn">
              <svg class="btn-icon" viewBox="0 0 16 16" fill="none">
                <path d="M2 4h12M4 8h8M6 12h4" stroke="currentColor" stroke-width="1.5" stroke-linecap="round"/>
              </svg>
              Фильтры
            </button>
            <button class="action-btn">
              <svg class="btn-icon" viewBox="0 0 16 16" fill="none">
                <path d="M3 5h10M3 8h7M3 11h4" stroke="currentColor" stroke-width="1.5" stroke-linecap="round"/>
              </svg>
              Сортировка
            </button>
            <button class="action-btn">
              <svg class="btn-icon" viewBox="0 0 16 16" fill="none">
                <circle cx="8" cy="8" r="6" stroke="currentColor" stroke-width="1.5"/>
              </svg>
              Персонализация
            </button>
          </div>
        </div>
      </HeadBar>

      <!-- Динамический контент страниц -->
      <main class="page-content">
        <router-view :search-query="searchQuery" :active-tab="activeTab" />
      </main>
    </div>
  </div>

  <!-- Контейнер снакбаров (фиксированный слой выше потока) -->
  <div id="snackbar-container"></div>
</template>

<style scoped>
/* Корневой контейнер приложения на весь экран */
.app-layout {
  display: flex;
  width: 100vw;
  height: 100vh;
  background-color: var(--color-surface-default);
  color: var(--color-text-default);
  overflow: hidden;
  box-sizing: border-box;
}

/* Правая колонка: HeadBar сверху + Контент снизу */
.main-container {
  display: flex;
  flex-direction: column;
  flex: 1;
  height: 100%;
  overflow: hidden;
  background-color: var(--color-surface-default);
}

/* Область под страницы приложения */
.page-content {
  flex: 1;
  width: 100%;
  padding: 0;
  overflow-y: auto;
  box-sizing: border-box;
}

/* Контейнер снакбаров (фиксированный слой поверх всего) */
#snackbar-container {
  position: fixed;
  bottom: 24px;
  right: 24px;
  z-index: 100;
  display: flex;
  flex-direction: column;
  gap: 8px;
  pointer-events: none;
}

/* Управление элементами внутри HeadBar */
.headbar-library-controls {
  display: flex;
  align-items: center;
  gap: 16px;
  width: 100%;
  height: 100%;
}

/* Стили поисковой строки */
.search-box {
  display: flex;
  align-items: center;
  background-color: var(--color-surface-soft);
  border-radius: var(--radius-default);
  padding: 0 12px;
  height: 36px;
  width: 280px;
  box-sizing: border-box;
}

.search-icon {
  width: 16px;
  height: 16px;
  color: var(--color-text-secondary);
  flex-shrink: 0;
  margin-right: 8px;
}

.search-input {
  background: transparent;
  border: none;
  color: var(--color-text-default);
  font-size: 13px;
  outline: none;
  width: 100%;
}

.search-input::placeholder {
  color: var(--color-text-secondary);
}

/* Стили табов */
.tabs {
  display: flex;
  align-items: center;
  gap: 4px;
  background-color: var(--color-surface-soft);
  padding: 3px;
  border-radius: var(--radius-default);
}

.tab-btn {
  background: transparent;
  border: none;
  color: var(--color-text-secondary);
  padding: 6px 12px;
  font-size: 13px;
  border-radius: calc(var(--radius-default) - 2px);
  cursor: pointer;
  transition: all 0.15s ease;
}

.tab-btn:hover {
  color: var(--color-text-default);
}

.tab-btn.active {
  background-color: var(--color-surface-medium);
  color: var(--color-text-default);
  font-weight: 500;
}

/* Кнопки действий справа от табов */
.action-buttons-group {
  display: flex;
  align-items: center;
  gap: 8px;
}

.action-btn {
  display: flex;
  align-items: center;
  gap: 6px;
  background: transparent;
  border: 1px solid var(--color-border-secondary, rgba(255, 255, 255, 0.08));
  color: var(--color-text-secondary);
  padding: 0 12px;
  height: 36px;
  border-radius: var(--radius-default);
  font-size: 13px;
  cursor: pointer;
  transition: all 0.15s ease;
}

.action-btn:hover {
  background-color: var(--color-surface-soft);
  color: var(--color-text-default);
}

.btn-icon {
  width: 14px;
  height: 14px;
}
</style>