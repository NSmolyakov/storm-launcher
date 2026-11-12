<script setup lang="ts">
import { ref } from 'vue'
import BaseButton from "@/components/ui/BaseButton.vue";

// Пропсы или состояние для демонстрации двух состояний (обычное / загрузка-подготовка)
const isLaunching = ref(false)

// Пример данных игры
const game = ref({
  title: 'Astral Nomad',
  playTime: '17 часов 43 минуты',
  lastPlayed: 'Вчера',
  isFavorite: true,
  isolationPath: 'home/admin/StormLauncher/AstralNomad',
  protonVersion: 'Proton Cachy OS latest',
  launchParams: 'Отсутствуют',
  developer: 'Astral Studio',
  publisher: 'Astral Studio',
  version: '0.3.4',
  size: '12 GB',
  description: 'Astral Nomad — это RPG с открытым миром, где вам предстоит исследовать планеты неизученной и далёкой системы.'
})

const handlePlay = () => {
  isLaunching.value = true
  // Симуляция запуска / подготовки
}
</script>

<template>
  <div class="game-view">
    <!-- Hero Banner / Шапка игры -->
    <div class="game-hero">
      <div class="game-poster-wrapper">
        <!-- Заглушка постера или изображение -->
        <div class="game-poster-placeholder">
          <span>ASTRAL NOMAD</span>
        </div>
      </div>

      <div class="game-hero-content">
        <h1>{{ game.title }}</h1>

        <!-- Блок действий -->
        <div class="game-actions-row">
          <template v-if="!isLaunching">
            <BaseButton
                variant="primary"
                size="lg"
                icon-name="Play"
                @click="handlePlay"
            >
              Играть
            </BaseButton>

            <div class="game-meta-stats">
              <span>Время в игре: <strong>{{ game.playTime }}</strong></span>
              <span class="separator">|</span>
              <span>Последний запуск: <strong>{{ game.lastPlayed }}</strong></span>
            </div>
          </template>

          <template v-else>
            <!-- Состояние подготовки -->
            <div class="launching-status-container">
              <BaseButton
                  disabled:true
                  variant:primary
                  size:lg
                  >Готовим к запуску</BaseButton>
              <div class="progress-block">
                <p class="progress-percent">88%</p>
                <div class="progress-block-description">
                  <p class="progress-label text-caption">Установка слоя совместимости </p>
                  <p>{{ game.protonVersion }}</p></div>

              </div>
              <span class="progress-separator">›</span>
              <div class="progress-block no-active">
                <span class="progress-percent">00%</span>
                <span class="progress-label">Создание изолированной среды<br>{{ game.isolationPath }}</span>
              </div>
            </div>
          </template>
        </div>

        <!-- Второстепенные действия -->
        <div class="game-sub-actions">
          <button class="text-action-btn" >
           <img src="@/assets/icons/stylized/Heart-Stylized.svg" alt="Favorites" />
            Добавить в избранное
          </button>
          <span class="separator">|</span>
          <button class="text-action-btn">
            <img src="@/assets/icons/stylized/Settings-Stylized.svg" alt="Settings">
            Настройки игры
          </button>
        </div>
      </div>
    </div>

    <!-- Секция: Изолированная среда -->
    <section class="game-card-section">
      <div class="section-icon-wrap">
        <img src="@/assets/icons/stylized/Isolated-Environment.svg" alt="Isolated Environment" />
      </div>
      <div class="section-body">
        <h2>Изолированная среда</h2>
        <p class="section-text">Расположение изолированного слоя: {{ game.isolationPath }}</p>
        <p class="section-text">Выбранный слой совместимости: {{ game.protonVersion }}</p>
        <button class="link-btn">Изменить</button>
      </div>
    </section>

    <!-- Секция: Дополнительные параметры запуска -->
    <section class="game-card-section">
      <img src="@/assets/icons/stylized/Code-Stylized.svg" alt="Code" />
      <div class="section-body">
        <h2>Дополнительные пареметры запуска</h2>
        <p class="section-text">{{ game.launchParams }}</p>
        <button class="link-btn">Изменить</button>
      </div>
    </section>

    <!-- Секция: Об игре -->
    <section class="game-card-section">
      <img src="../assets/icons/stylized/Sticker-Stylized.svg" alt="Об игре" />
      <div class="section-body">
        <h2>Об игре</h2>
        <div class="about-grid">
          <p>Разработчик: <span>{{ game.developer }}</span></p>
          <p>Издатель: <span>{{ game.publisher }}</span></p>
          <p>Установленная версия: <span>{{ game.version }}</span></p>
          <p>Размер: <span>{{ game.size }}</span></p>
        </div>
        <p class="game-description-text">{{ game.description }}</p>
      </div>
    </section>
  </div>
</template>

<style scoped>
.game-view {
  display: flex;
  flex-direction: column;
  gap: 24px;
  padding: 0 32px;
  box-sizing: border-box;
  width: 100%;
  margin: 0 auto;
  overflow-y: auto;
}

h1 {
  font-size: 32px;
  font-weight: 700;
  color: var(--color-text-default);
  margin: 0;
  line-height: 1.2;
}

h2 {
  font-size: 18px;
  font-weight: 600;
  color: var(--color-text-default);
  margin: 0 0 12px 0;
}

/* Hero Section */
.game-hero {
  display: flex;
  gap: 32px;
  align-items: center;
}

.game-poster-wrapper {
  width: 200px;
  height: 280px;
  flex-shrink: 0;
  border-radius: var(--radius-default, 8px);
  background: linear-gradient(135deg, #2b1d5c 0%, #121824 100%);
  display: flex;
  align-items: center;
  justify-content: center;
  box-shadow: 0 12px 24px rgba(0, 0, 0, 0.4);
  overflow: hidden;
}

.game-poster-placeholder span {
  color: var(--color-text-default);
  font-weight: 700;
  font-size: 14px;
  text-align: center;
  padding: 0 12px;
}

.game-hero-content {
  display: flex;
  flex-direction: column;
  gap: 20px;
  flex: 1;
}

.game-actions-row {
  display: flex;
  align-items: center;
  gap: 24px;
}

.game-meta-stats {
  display: flex;
  align-items: center;
  gap: 12px;
  color: var(--color-text-secondary);
  font-size: 14px;
}

.game-meta-stats strong {
  color: var(--color-text-default);
}

.separator {
  color: var(--color-border-primary);
}

.game-sub-actions {
  display: flex;
  align-items: center;
  gap: 16px;
}

.text-action-btn {
  background: transparent;
  border: none;
  color: var(--color-text-secondary);
  cursor: pointer;
  font-size: 14px;
  display: flex;
  align-items: center;
  gap: 6px;
  padding: 0;
  transition: color 0.2s ease;
}

.text-action-btn:hover {
  color: var(--color-text-default);
}

/* Карточки-секции */
.game-card-section {
  display: flex;
  gap: 20px;
  background-color: var(--color-surface-soft);
  border-radius: var(--radius-default, 8px);
  padding: 24px;
  box-sizing: border-box;
  align-items: start;
}

.section-icon-wrap {
  display: flex;
  align-items: center;
  justify-content: center;
  flex-shrink: 0;
}

.section-body {
  display: flex;
  flex-direction: column;
  gap: 6px;
  flex: 1;
}

.section-text {
  color: var(--color-text-secondary);
  margin: 0;
}

.link-btn {
  background: transparent;
  border: none;
  color: var(--color-text-primary);
  cursor: pointer;
  padding: 4px 0 0 0;
  text-align: left;
  width: fit-content;
}

.about-grid {
  display: flex;
  flex-direction: column;
  margin-bottom: 8px;
}

.about-grid p {
  color: var(--color-text-secondary);
  font-size: 14px;
  margin: 0;
}

.about-grid span {
  color: var(--color-text-default);
}

.game-description-text {
  color: var(--color-text-secondary);
  font-size: 14px;
  margin: 8px 0 0 0;
  line-height: 1.6;
}

/* Состояние загрузки / подготовки к запуску */
.launching-status-container {
  display: flex;
  align-items: center;
  gap: 16px;
}

.progress-block {
  display: flex;
  flex-direction: row;
  align-items: center;
  gap: 8px;
}

.progress-percent {
  color: var(--color-text-default);
  font-weight: 400;
  font-size: 38px;
  line-height: 38px;
}

.progress-block-description{
  display: flex;
  flex-direction: column;
}

.progress-separator {
  color: var(--color-text-secondary);
  font-weight: 700;
}

.no-active{
  opacity: 32%;
}

</style>