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
}
