<script setup lang="ts">
// Здесь будут настройки темы, шрифтов и анимаций
</script>

<template>
  <div class="settings-section">
    <h3 class="section-title">Внешний вид</h3>
    <div class="placeholder-content">
      <p>Настройки интерфейса и тем оформления</p>
    </div>
  </div>
</template>

<style scoped>
.settings-section {
  display: flex;
  flex-direction: column;
  gap: 16px;
}

.section-title {
  font-size: 18px;
  font-weight: 500;
  color: var(--color-text-default, #ffffff);
  margin: 0;
}

.placeholder-content {
  color: var(--color-text-secondary, rgba(255, 255, 255, 0.6));
  font-size: 14px;
}
</style>