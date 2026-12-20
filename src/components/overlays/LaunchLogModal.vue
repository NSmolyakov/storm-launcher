<script setup lang="ts">
import { computed, onMounted, onUnmounted, ref, watch } from 'vue'
import { invoke } from '@tauri-apps/api/core'
import BaseModal from '@/components/ui/BaseModal.vue'
import BaseButton from '@/components/ui/BaseButton.vue'

const props = defineProps<{
  isOpen: boolean
  gameId: string
}>()

const emit = defineEmits<{
  (e: 'close'): void
}>()

const logContent = ref('')
const isLoading = ref(false)
const loadError = ref<string | null>(null)
const isCopied = ref(false)
let copyResetTimer: ReturnType<typeof setTimeout> | null = null

const hasLog = computed(() => logContent.value.length > 0)
const canCopy = computed(() => hasLog.value && !isLoading.value && !loadError.value)

function clearCopyTimer() {
  if (copyResetTimer) {
    clearTimeout(copyResetTimer)
    copyResetTimer = null
  }
}

async function fetchLaunchLog() {
  const id = props.gameId.trim()
  if (!id) {
    logContent.value = ''
    loadError.value = null
    return
  }

  isLoading.value = true
  loadError.value = null

  try {
    const result = await invoke<string>('read_launch_log', { gameId: id })
    logContent.value = typeof result === 'string' ? result : ''
  } catch (err) {
    const message = typeof err === 'string' ? err : err instanceof Error ? err.message : String(err)
    loadError.value = message
    logContent.value = ''
  } finally {
    isLoading.value = false
  }
}

async function handleCopy() {
  if (!canCopy.value) return
  try {
    await navigator.clipboard.writeText(logContent.value)
    isCopied.value = true
    clearCopyTimer()
    copyResetTimer = setTimeout(() => {
      isCopied.value = false
    }, 2000)
  } catch {
    // Fallback для сред без Clipboard API
    const textarea = document.createElement('textarea')
    textarea.value = logContent.value
    textarea.style.position = 'fixed'
    textarea.style.opacity = '0'
    document.body.appendChild(textarea)
    textarea.select()
    try {
      document.execCommand('copy')
      isCopied.value = true
      clearCopyTimer()
      copyResetTimer = setTimeout(() => {
        isCopied.value = false
      }, 2000)
    } finally {
      document.body.removeChild(textarea)
    }
  }
}

function handleKeydown(event: KeyboardEvent) {
  if (props.isOpen && event.key === 'Escape') {
    emit('close')
  }
}

watch(
  () => [props.isOpen, props.gameId] as const,
  ([isOpen]) => {
    clearCopyTimer()
    isCopied.value = false
    if (isOpen) {
      void fetchLaunchLog()
    }
  }
)

onMounted(() => {
  window.addEventListener('keydown', handleKeydown)
})

onUnmounted(() => {
  clearCopyTimer()
  window.removeEventListener('keydown', handleKeydown)
})
</script>

<template>
  <BaseModal
    :is-open="props.isOpen"
    title="Логи запуска"
    max-width="760px"
    @close="emit('close')"
  >
    <div class="launch-log-scroll">
      <p v-if="isLoading" class="launch-log-empty text-body-small">
        Загрузка логов...
      </p>
      <p v-else-if="loadError" class="launch-log-empty text-body-small">
        {{ loadError }}
      </p>
      <pre v-else-if="hasLog" class="launch-log-content">{{ logContent }}</pre>
      <p v-else class="launch-log-empty text-body-small">
        Лог ещё не создан — появится после первого запуска
      </p>
    </div>

    <template #footer>
      <BaseButton
        variant="secondary"
        size="lg"
        block
        :disabled="!canCopy"
        @click="handleCopy"
      >
        {{ isCopied ? 'Скопировано' : 'Скопировать' }}
      </BaseButton>
    </template>
  </BaseModal>
</template>

<style scoped>
.launch-log-scroll {
  flex: 1;
  min-height: 220px;
  max-height: 60vh;
  overflow-y: auto;
  overflow-x: hidden;
  padding-right: 4px;
}

.launch-log-content {
  margin: 0;
  font-family: ui-monospace, 'Ubuntu Mono', 'DejaVu Sans Mono', monospace;
  font-size: 14px;
  line-height: 18px;
  letter-spacing: 0;
  color: var(--color-text-default);
  white-space: pre-wrap;
  overflow-wrap: anywhere;
  user-select: text;
}

.launch-log-empty {
  color: var(--color-text-secondary);
  margin: 0;
}
</style>
