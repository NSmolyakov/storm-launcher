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
            <img src="@/assets/icons/stylized/Search-Stylized.svg" alt="Поиск"/>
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
          </div>

          <!-- Кнопки действий (Фильтры, Сортировка, Персонализация) -->
          <div class="action-buttons-group">
            <button class="action-btn">
              <img src="@/assets/icons/stylized/Filters-Stylized.svg" alt="Фильтры"/>
              Фильтры
            </button>
            <button class="action-btn">
              <img src="@/assets/icons/stylized/Sort-Stylized.svg" alt="Сортировка"/>
              Сортировка
            </button>
            <button class="action-btn">
              <img src="@/assets/icons/stylized/Edit-Stylized.svg" alt="Персонализация"/>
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
  height: 48px;
  width: 100%;
  gap: 12px;
  box-sizing: border-box;
}

.search-input {
  background: transparent;
  border: none;
  color: var(--color-text-default);
  font-size: var(--font-size-body-medium);
  outline: none;
  width: 100%;
}

.search-input::placeholder {
  color: var(--color-text-secondary);
}

/* Стили табов */
.tabs {
  display: flex;
  height: 48px;
  align-items: center;
  background-color: var(--color-surface-soft);
  border-radius: var(--radius-default);
}

.tab-btn {
  background: transparent;
  height: 100%;
  border: none;
  color: var(--color-text-secondary);
  padding: 8px 12px;
  font-size: var(--font-size-body-medium);
  border-radius: calc(var(--radius-default) - 2px);
  cursor: pointer;
  transition: all 0.15s ease;
}

.tab-btn:hover {
  color: var(--color-text-default);
  background-color: var(--color-surface-medium);
}

.tab-btn.active {
  background-color: var(--color-surface-medium);
  color: var(--color-text-primary);
  font-weight: 400;
}

/* Кнопки действий справа от табов */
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
}

.btn-icon {
  width: 16px;
  height: 16px;
}
</style>