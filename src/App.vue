<script setup lang="ts">
import Sidebar from '@/components/shell/Sidebar.vue'
import HeadBar from '@/components/shell/HeadBar.vue'
import AddGameModal from '@/components/overlays/AddGameModal.vue'
import { useAddGameModal } from '@/composables/library'

const { isAddGameModalOpen, openAddGameModal, closeAddGameModal } = useAddGameModal()
</script>

<template>
  <div class="app-layout">
    <!-- Передаем обработчик в сайдбар -->
    <Sidebar @open-add-game="openAddGameModal" />

    <div class="main-container">
      <HeadBar />
      <router-view />
    </div>

    <!-- Модалка висит в корне и управляется стейтом -->
    <AddGameModal
        :is-open="isAddGameModalOpen"
        @close="closeAddGameModal"
    />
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