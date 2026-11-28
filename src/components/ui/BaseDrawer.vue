<script setup lang="ts">
import { onMounted, onUnmounted } from 'vue'
import arrowLeftIcon from '@/assets/icons/stylized/ArrowLeft-Stylized.svg'

const props = withDefaults(
    defineProps<{
      open: boolean
      title: string
      closeOnBackdrop?: boolean
      closeOnEsc?: boolean
    }>(),
    {
      closeOnBackdrop: true,
      closeOnEsc: true,
    },
)

const emit = defineEmits<{
  (e: 'update:open', value: boolean): void
  (e: 'close'): void
}>()

const close = () => {
  emit('update:open', false)
  emit('close')
}

const handleBackdropClick = () => {
  if (props.closeOnBackdrop) {
    close()
  }
}

const handleKeydown = (event: KeyboardEvent) => {
  if (props.closeOnEsc && props.open && event.key === 'Escape') {
    close()
  }
}

onMounted(() => {
  window.addEventListener('keydown', handleKeydown)
})

onUnmounted(() => {
  window.removeEventListener('keydown', handleKeydown)
})
</script>

<template>
  <Teleport to="body">
    <Transition name="drawer">
      <div
          v-if="open"
          class="base-drawer-backdrop"
          @click="handleBackdropClick"
      >
        <aside
            class="base-drawer"
            role="dialog"
            :aria-label="title"
            @click.stop
        >
          <header class="base-drawer__header">
            <h2 class="base-drawer__title">{{ title }}</h2>
            <button
                type="button"
                class="base-drawer__close"
                aria-label="Скрыть панель"
                @click="close"
            >
              <img
                  :src="arrowLeftIcon"
                  alt=""
                  aria-hidden="true"
                  class="base-drawer__chevron"
              />
            </button>
          </header>

          <div class="base-drawer__body">
            <slot />
          </div>
        </aside>
      </div>
    </Transition>
  </Teleport>
</template>

<style scoped>
.base-drawer-backdrop {
  position: fixed;
  inset: 0;
  z-index: 50;
  display: flex;
  justify-content: flex-end;
  background: rgba(0, 0, 0, 0.45);
}

.base-drawer {
  width: 480px;
  max-width: 100vw;
  height: 100%;
  display: flex;
  flex-direction: column;
  background: var(--color-surface-default);
  border-radius: 8px 0 0 8px;
  overflow: hidden;
}

.base-drawer__header {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 12px;
  padding: 20px 24px 16px;
}

.base-drawer__title {
  margin: 0;
}

.base-drawer__close {
  display: inline-flex;
  align-items: center;
  justify-content: center;
  width: 28px;
  height: 28px;
  padding: 0;
  border: 0;
  border-radius: 6px;
  background: transparent;
  color: var(--text-secondary, rgba(255, 255, 255, 0.72));
  cursor: pointer;
  transition: background-color 0.15s ease, color 0.15s ease;
}

.base-drawer__close:hover {
  background: rgba(255, 255, 255, 0.08);
  color: var(--text-primary, #ffffff);
}

.base-drawer__chevron {
  font-size: 20px;
  line-height: 1;
}

.base-drawer__body {
  flex: 1;
  overflow-y: auto;
  padding: 8px 24px 24px;
  display: flex;
  flex-direction: column;
  gap: 20px;
}

.drawer-enter-active,
.drawer-leave-active {
  transition: opacity 0.2s ease;
}

.drawer-enter-active .base-drawer,
.drawer-leave-active .base-drawer {
  transition: transform 0.22s cubic-bezier(0.2, 0.8, 0.2, 1);
}

.drawer-enter-from,
.drawer-leave-to {
  opacity: 0;
}

.drawer-enter-from .base-drawer,
.drawer-leave-to .base-drawer {
  transform: translateX(100%);
}
</style>