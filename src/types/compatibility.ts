export type CompatibilityLayerSource = 'storm' | 'steam' | 'heroic' | 'system'

export interface CompatibilityLayer {
  id: string
  name: string
  info: string
  path: string
  source: CompatibilityLayerSource
  isDefault: boolean
  installed: boolean
  removable: boolean
  version?: string
}

export interface RemoteCompatibilityLayer {
  id: string
  name: string
  version: string
  family: 'ge' | 'cachyos' | string
  publishedAt: string
  dateLabel: string
  downloadUrl: string
  fileName: string
  sizeBytes: number
  sizeLabel: string
  installed: boolean
}
