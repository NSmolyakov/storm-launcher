<script setup lang="ts">
interface Props {
  isOpen: boolean
  title?: string
}

withDefaults(defineProps<Props>(), {
  isOpen: false,
  title: ''
})

const emit = defineEmits<{
  (e: 'close'): void
}>()
</script>

<template>
  <transition name="modal-fade">
    <div v-if="isOpen" class="modal-backdrop" @click.self="emit('close')">
      <div class="modal-container">
        <!-- Шапка -->
        <div class="modal-header">
            <h2>{{ title }}</h2>

          <button class="modal-close-btn" @click="emit('close')" aria-label="Закрыть">
            <svg width="16" height="16" viewBox="0 0 16 16" fill="none" xmlns="http://www.w3.org/2000/svg">
              <path d="M12 4L4 12M4 4L12 12" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round"/>
            </svg>
          </button>
        </div>

        <!-- Тело модалки с прокруткой -->
        <div class="modal-body">
          <slot />
        </div>

        <!-- Футер (рендерим только если передан слот) -->
        <div v-if="$slots.footer" class="modal-footer">
          <slot name="footer" />
        </div>
      </div>
    </div>
  </transition>
</template>

<style scoped>
.modal-backdrop {
  position: fixed;
  inset: 0;
  background-color: rgba(0, 0, 0, 0.75);
  display: flex;
  align-items: center;
  justify-content: center;
  z-index: 1000;
  backdrop-filter: blur(4px);
  padding: 24px;
  box-sizing: border-box;
  transition: opacity 0.3s ease;
}

.modal-container {
  display: flex;
  flex-direction: column;
  width: 100%;
  max-width: 720px;
  max-height: 90vh;
  background-color: var(--color-surface-default);
  border-radius: var(--radius-default, 8px);
  box-shadow: 0 24px 48px rgba(0, 0, 0, 0.6);
  overflow: hidden;
  box-sizing: border-box;
  transition: transform 0.3s cubic-bezier(0.16, 1, 0.3, 1), opacity 0.3s ease;
}

.modal-header {
  display: flex;
  align-items: center;
  justify-content: space-between;
  padding: 20px 32px;
  flex-shrink: 0;
}

.modal-close-btn {
  display: flex;
  align-items: center;
  justify-content: center;
  background: transparent;
  border: none;
  color: var(--color-text-secondary);
  cursor: pointer;
  padding: 4px;
  transition: color 0.2s ease;
}

.modal-close-btn:hover {
  color: var(--color-text-default);
}

.modal-body {
  flex: 1;
  padding: 8px 32px;
  overflow-y: auto;
  box-sizing: border-box;
  display: flex;
  flex-direction: column;
  gap: 20px;
}

.modal-footer {
  padding: 32px 32px;
  background-color: var(--color-surface-medium);
  flex-shrink: 0;
  display: flex;
  align-items: center;
}

.modal-fade-enter-active,
.modal-fade-leave-active {
  transition: opacity 0.3s ease;
}

.modal-fade-enter-from,
.modal-fade-leave-to {
  opacity: 0;
}

/* Эффектный вылет/наплыв самого окна */
.modal-fade-enter-active .modal-container {
  animation: modal-appear 0.3s cubic-bezier(0.16, 1, 0.3, 1) forwards;
}

.modal-fade-leave-active .modal-container {
  animation: modal-appear 0.2s cubic-bezier(0.16, 1, 0.3, 1) reverse forwards;
}

@keyframes modal-appear {
  0% {
    opacity: 0;
    transform: translateY(16px) scale(0.96);
  }
  100% {
    opacity: 1;
    transform: translateY(0) scale(1);
  }
}

</style>