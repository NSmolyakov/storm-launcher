<script setup lang="ts">
import { ref, shallowRef } from 'vue'
import NavItem from '@/components/shell/NavItem.vue' // проверь путь до NavItem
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
          <NavItem
              v-for="tab in tabs"
              :key="tab.id"
              :label="tab.label"
              :active="activeTab === tab.id"
              @click="selectTab(tab)"
          />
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
  display: flex;
  flex-direction: column;
  flex: 1;
  padding: 16px 24px;
  box-sizing: border-box;
  overflow-y: auto;
  gap: 24px;
}

.settings-container {
  display: flex;
  flex-direction: row;
  width: 100%;
  gap: 48px;
}

.settings-sidebar {
  width: 308px;
  display: flex;
  flex-direction: column;
  gap: 16px;
}

.settings-nav {
  display: flex;
  flex-direction: column;
  background: rgba(0, 0, 0, 0.25);
  border-radius: 8px;
  overflow: hidden;
}

.settings-content {
  flex: 1;
}
</style>