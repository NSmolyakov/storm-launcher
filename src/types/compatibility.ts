export type CompatibilityLayerSource = 'storm' | 'steam' | 'heroic' | 'system'

export type CompatibilityLayerFamily = 'ge' | 'cachyos' | 'wineland' | (string & {})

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
  family?: CompatibilityLayerFamily
  dateLabel?: string
  sizeLabel?: string
  experimental?: boolean
}

export interface RemoteCompatibilityLayer {
  id: string
  name: string
  version: string
  family: CompatibilityLayerFamily
  publishedAt: string
  dateLabel: string
  downloadUrl: string
  fileName: string
  sizeBytes: number
  sizeLabel: string
  installed: boolean
  experimental?: boolean
}

export function formatOptionalMeta(parts: Array<string | null | undefined>): string {
  return parts
    .map((part) => (part ?? '').trim())
    .filter((part) => part.length > 0 && part !== '—')
    .join(' | ')
}
