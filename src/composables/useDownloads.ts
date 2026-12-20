import { computed, ref } from 'vue'
import { invoke } from '@tauri-apps/api/core'
import { listen } from '@tauri-apps/api/event'
import type {
  DownloadCompletedPayload,
  DownloadErrorPayload,
  DownloadItem,
  DownloadProgressPayload,
  DownloadStatus,
  EnqueueDownloadInput,
} from '@/types/downloads'

const downloads = ref<DownloadItem[]>([])
const isPaused = ref(false)
const completedSequence = ref(0)

const startedBackendIds = new Set<string>()
let listenersPromise: Promise<void> | null = null

function clampProgress(value: number): number {
  if (!Number.isFinite(value)) return 0
  return Math.max(0, Math.min(100, value))
}

function isPendingStatus(status: DownloadStatus): boolean {
  return status === 'downloading' || status === 'paused' || status === 'queued'
}

async function startBackendDownloadIfNeeded(item: DownloadItem) {
  if (item.kind !== 'compatibility_layer' || !item.url) return
  if (item.status !== 'downloading') return
  if (startedBackendIds.has(item.id)) return

  startedBackendIds.add(item.id)
  try {
    await invoke('download_compatibility_layer', {
      request: {
        id: item.id,
        title: item.title,
        url: item.url,
        fileName: item.fileName ?? `${item.id}.tar.gz`,
        sizeBytes: item.sizeBytes,
        version: item.version,
        family: item.family,
        dateLabel: item.date ?? item.subtitle,
        sizeLabel: item.sizeLabel,
      },
    })
  } catch (err) {
    startedBackendIds.delete(item.id)
    const message = err instanceof Error ? err.message : String(err)
    const current = downloads.value.find((entry) => entry.id === item.id)
    if (current) {
      current.status = 'error'
      current.error = message
      promoteNextQueued()
    }
  }
}

function promoteNextQueued() {
  const hasActive = downloads.value.some(
    (item) => item.status === 'downloading' || item.status === 'paused'
  )

  if (!hasActive) {
    const nextQueued = downloads.value.find((item) => item.status === 'queued')
    if (nextQueued) {
      nextQueued.status = isPaused.value ? 'paused' : 'downloading'
      if (nextQueued.status === 'downloading') {
        void startBackendDownloadIfNeeded(nextQueued)
      }
      return
    }
  }

  const hasPending = downloads.value.some((item) => isPendingStatus(item.status))
  if (!hasPending) {
    isPaused.value = false
  }
}

function ensureTauriListeners() {
  if (listenersPromise) return
  listenersPromise = (async () => {
    try {
      await Promise.all([
        listen<DownloadProgressPayload>('download-progress', (event) => {
          const { id, progress, status } = event.payload
          const item = downloads.value.find((entry) => entry.id === id)
          if (!item) return
          if (item.status === 'completed' || item.status === 'error') return

          item.progress = clampProgress(progress)
          if (status === 'downloading' || status === 'paused') {
            item.status = isPaused.value ? 'paused' : status
          }
        }),
        listen<DownloadCompletedPayload>('download-completed', (event) => {
          const { id, targetPath } = event.payload
          startedBackendIds.delete(id)
          const item = downloads.value.find((entry) => entry.id === id)
          if (item) {
            if (targetPath) {
              item.targetPath = targetPath
            }
            item.progress = 100
            item.status = 'completed'
            item.error = undefined
          }
          completedSequence.value += 1
          promoteNextQueued()
        }),
        listen<DownloadErrorPayload>('download-error', (event) => {
          const { id, progress, error } = event.payload
          startedBackendIds.delete(id)
          const item = downloads.value.find((entry) => entry.id === id)
          if (item) {
            item.progress = clampProgress(progress)
            item.status = 'error'
            item.error = error
          }
          promoteNextQueued()
        }),
      ])
    } catch {
      // Игнорируем вне среды Tauri (например, в dev-браузере)
    }
  })()
}

const activeDownload = computed<DownloadItem | null>(
  () =>
    downloads.value.find(
      (item) => item.status === 'downloading' || item.status === 'paused'
    ) ?? null
)

const queuedDownloads = computed<DownloadItem[]>(() =>
  downloads.value.filter((item) => item.status === 'queued')
)

const completedDownloads = computed<DownloadItem[]>(() =>
  downloads.value.filter((item) => item.status === 'completed')
)

const totalPendingCount = computed<number>(
  () => downloads.value.filter((item) => isPendingStatus(item.status)).length
)

const totalDownloadsCount = computed<number>(
  () =>
    completedDownloads.value.length +
    (activeDownload.value ? 1 : 0) +
    queuedDownloads.value.length
)

export function useDownloads() {
  ensureTauriListeners()

  const enqueueDownload = (input: EnqueueDownloadInput): DownloadItem => {
    const trimmedId = input.id?.trim()
    if (trimmedId) {
      const existingPending = downloads.value.find(
        (item) => item.id === trimmedId && isPendingStatus(item.status)
      )
      if (existingPending) {
        return existingPending
      }
      downloads.value = downloads.value.filter((item) => item.id !== trimmedId)
    }

    if (totalPendingCount.value === 0) {
      isPaused.value = false
    }

    const id =
      trimmedId || `download_${Date.now()}_${Math.random().toString(36).slice(2, 7)}`
    const initialStatus: DownloadStatus = activeDownload.value
      ? 'queued'
      : isPaused.value
        ? 'paused'
        : 'downloading'

    const item: DownloadItem = {
      id,
      title: input.title.trim(),
      subtitle: input.subtitle?.trim() || undefined,
      date: input.date?.trim() || undefined,
      sizeLabel: input.sizeLabel?.trim() ?? '',
      progress: clampProgress(input.progress ?? 0),
      status: initialStatus,
      kind: input.kind,
      targetPath: input.targetPath?.trim() || undefined,
      url: input.url?.trim() || undefined,
      fileName: input.fileName?.trim() || undefined,
      sizeBytes: input.sizeBytes,
      version: input.version?.trim() || undefined,
      family: input.family?.trim() || undefined,
    }

    downloads.value = [...downloads.value, item]

    if (item.status === 'downloading') {
      void startBackendDownloadIfNeeded(item)
    }

    return item
  }

  const togglePauseAll = () => {
    if (totalPendingCount.value === 0) {
      isPaused.value = false
      return
    }

    isPaused.value = !isPaused.value

    if (isPaused.value) {
      for (const item of downloads.value) {
        if (item.status === 'downloading') {
          item.status = 'paused'
          if (startedBackendIds.has(item.id)) {
            void invoke('pause_download', { id: item.id }).catch(() => {})
          }
        }
      }
      return
    }

    for (const item of downloads.value) {
      if (item.status === 'paused') {
        item.status = 'downloading'
        if (startedBackendIds.has(item.id)) {
          void invoke('resume_download', { id: item.id }).catch(() => {})
        } else {
          void startBackendDownloadIfNeeded(item)
        }
      }
    }
    promoteNextQueued()
  }

  const updateDownloadProgress = (
    id: string,
    progress: number,
    status?: DownloadStatus,
    error?: string
  ) => {
    const item = downloads.value.find((entry) => entry.id === id)
    if (!item) return

    item.progress = clampProgress(progress)

    if (status !== undefined) {
      item.status = status
    }

    if (error !== undefined) {
      item.error = error
    }

    if (status === 'completed' || status === 'error') {
      startedBackendIds.delete(id)
      if (status === 'completed') {
        completedSequence.value += 1
      }
      promoteNextQueued()
    }
  }

  const completeDownload = (id: string) => {
    startedBackendIds.delete(id)
    const item = downloads.value.find((entry) => entry.id === id)
    if (!item) return

    item.progress = 100
    item.status = 'completed'
    item.error = undefined
    completedSequence.value += 1
    promoteNextQueued()
  }

  const removeDownload = (id: string) => {
    if (startedBackendIds.has(id)) {
      startedBackendIds.delete(id)
      void invoke('cancel_download', { id }).catch(() => {})
    }
    downloads.value = downloads.value.filter((entry) => entry.id !== id)
    promoteNextQueued()
  }

  const clearCompleted = () => {
    downloads.value = downloads.value.filter((entry) => entry.status !== 'completed')
  }

  const isDownloadPending = (id: string): boolean => {
    return downloads.value.some((entry) => entry.id === id && isPendingStatus(entry.status))
  }

  const getDownloadById = (id: string): DownloadItem | null => {
    return downloads.value.find((entry) => entry.id === id) ?? null
  }

  return {
    downloads,
    completedDownloads,
    activeDownload,
    queuedDownloads,
    totalPendingCount,
    totalDownloadsCount,
    isPaused,
    completedSequence,
    isDownloadPending,
    getDownloadById,
    enqueueDownload,
    togglePauseAll,
    updateDownloadProgress,
    completeDownload,
    removeDownload,
    clearCompleted,
  }
}
