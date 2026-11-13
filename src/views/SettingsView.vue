<script setup lang="ts">
import { ref, shallowRef } from 'vue'
import LaunchParamsSettings from '@/components/settings/LaunchParamsSettings.vue'
import CompatibilitySettings from '@/components/settings/CompatibilitySettings.vue'
import AppearanceSettings from '@/components/settings/AppearanceSettings.vue'
import About from '@/components/settings/About.vue'

const activeTab = ref('launch-params')

const tabs = [
  { id: 'launch-params', label: 'Параметры запуска', component: LaunchParamsSettings },
  { id: 'compatibility', label: 'Слои совместимости', component: CompatibilitySettings },
  { id: 'appearance', label: 'Внешний вид', component: AppearanceSettings },
  { id: 'about', label: 'О приложении', component: About },
]

const currentComponent = shallowRef(LaunchParamsSettings)

const selectTab = (tab: typeof tabs[0]) => {
  activeTab.value = tab.id
  currentComponent.value = tab.component
}
</script>

<template>
  <div class="settings-view">
    <h1>Настройки</h1>
    <div class="settings-container">
      <aside class="settings-sidebar">

        <nav class="settings-nav">
          <button
              v-for="tab in tabs"
              :key="tab.id"
              class="settings-nav-item"
              :class="{ active: activeTab === tab.id }"
              @click="selectTab(tab)"
          >
            {{ tab.label }}
          </button>
        </nav>
      </aside>

      <main class="settings-content">
        <component :is="currentComponent" />
      </main>

    </div>
  </div>
</template>

<style scoped>
.settings-view {
  flex-direction: column;
  display: flex;
  flex: 1;
  padding: 16px 24px;
  box-sizing: border-box;
  overflow-y: auto;
  gap: 32px;
}

.settings-container {
  display: flex;
  flex-direction: row;
  width: 100%;
  gap: 48px;
}

.settings-sidebar {
  width: 260px;
  display: flex;
  flex-direction: column;
  gap: 16px;
}

.settings-sidebar h2 {
  font-size: 24px;
  font-weight: 600;
  color: var(--color-text-default);
  margin: 0 0 12px 0;
}

.settings-nav {
  description: flex;
  display: flex;
  flex-direction: column;
  gap: 4px;
}

.settings-nav-item {
  background: transparent;
  border: none;
  text-align: left;
  padding: 10px 12px;
  font-size: 14px;
  color: var(--color-text-secondary);
  border-radius: var(--radius-default, 6px);
  cursor: pointer;
  transition: all 0.2s ease;
}

.settings-nav-item:hover {
  color: var(--color-text-default);
  background: rgba(255, 255, 255, 0.03);
}

.settings-nav-item.active {
  color: var(--color-text-default);
  background: rgba(255, 255, 255, 0.06);
  font-weight: 500;
}

.settings-content {
  flex: 1;
}
</style>