export type DownloadStatus = 'downloading' | 'paused' | 'queued' | 'completed' | 'error'

export type DownloadKind = 'compatibility_layer' | 'game'

export interface DownloadItem {
  id: string
  title: string
  subtitle?: string
  date?: string
  sizeLabel: string
  progress: number
  status: DownloadStatus
  kind: DownloadKind
  targetPath?: string
  error?: string
  url?: string
  fileName?: string
  sizeBytes?: number
  version?: string
  family?: string
}

export interface EnqueueDownloadInput {
  id?: string
  title: string
  subtitle?: string
  date?: string
  sizeLabel?: string
  progress?: number
  kind: DownloadKind
  targetPath?: string
  url?: string
  fileName?: string
  sizeBytes?: number
  version?: string
  family?: string
}

export interface DownloadProgressPayload {
  id: string
  progress: number
  status: DownloadStatus
}

export interface DownloadCompletedPayload {
  id: string
  progress: number
  status: DownloadStatus
  targetPath?: string
}

export interface DownloadErrorPayload {
  id: string
  progress: number
  status: DownloadStatus
  error: string
}
