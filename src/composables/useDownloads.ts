import { computed, ref } from 'vue'
import type {
  DownloadItem,
  DownloadStatus,
  EnqueueDownloadInput,
} from '@/types/downloads'

const downloads = ref<DownloadItem[]>([])
const isPaused = ref(false)

function clampProgress(value: number): number {
  if (!Number.isFinite(value)) return 0
  return Math.max(0, Math.min(100, value))
}

function isPendingStatus(status: DownloadStatus): boolean {
  return status === 'downloading' || status === 'paused' || status === 'queued'
}

function promoteNextQueued() {
  const hasActive = downloads.value.some(
    (item) => item.status === 'downloading' || item.status === 'paused'
  )

  if (!hasActive) {
    const nextQueued = downloads.value.find((item) => item.status === 'queued')
    if (nextQueued) {
      nextQueued.status = isPaused.value ? 'paused' : 'downloading'
      return
    }
  }

  const hasPending = downloads.value.some((item) => isPendingStatus(item.status))
  if (!hasPending) {
    isPaused.value = false
  }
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

const totalPendingCount = computed<number>(
  () => downloads.value.filter((item) => isPendingStatus(item.status)).length
)

export function useDownloads() {
  const enqueueDownload = (input: EnqueueDownloadInput): DownloadItem => {
    const trimmedId = input.id?.trim()
    if (trimmedId) {
      const existingPending = downloads.value.find(
        (item) => item.id === trimmedId && isPendingStatus(item.status)
      )
      if (existingPending) {
        return existingPending
      }
      // Replace stale finished/errored entry with the same ID to keep keys unique.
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
    }

    downloads.value = [...downloads.value, item]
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
        }
      }
      return
    }

    for (const item of downloads.value) {
      if (item.status === 'paused') {
        item.status = 'downloading'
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
      promoteNextQueued()
    }
  }

  const completeDownload = (id: string) => {
    const item = downloads.value.find((entry) => entry.id === id)
    if (!item) return

    item.progress = 100
    item.status = 'completed'
    item.error = undefined
    promoteNextQueued()
  }

  const removeDownload = (id: string) => {
    downloads.value = downloads.value.filter((entry) => entry.id !== id)
    promoteNextQueued()
  }

  return {
    downloads,
    activeDownload,
    queuedDownloads,
    totalPendingCount,
    isPaused,
    enqueueDownload,
    togglePauseAll,
    updateDownloadProgress,
    completeDownload,
    removeDownload,
  }
}
