<!-- src/App.vue -->
<script setup lang="ts">
import Sidebar from '@/components/shell/Sidebar.vue'
import HeadBar from '@/components/shell/HeadBar.vue'
</script>

<template>
  <div class="app-layout">
    <Sidebar />

    <div class="main-container">
      <HeadBar />

      <!-- Страницы рендерятся здесь -->
      <router-view />
    </div>
  </div>
</template>

<style scoped>
.app-layout {
  display: flex;
  height: 100vh;
  width: 100vw;
  overflow: hidden;
}

.main-container {
  display: flex;
  flex-direction: column;
  flex: 1;
  overflow: hidden;
}
</style>