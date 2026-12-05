import type { GameSourceFilter } from '@/types/library'
import steamLogo from '@/assets/logos/Steam.svg'
import epicLogo from '@/assets/logos/Epic.svg'
import heroicLogo from '@/assets/logos/Heroic.svg'
import gogLogo from '@/assets/logos/GOG.svg'
import stormLogo from '@/assets/logos/Storm.svg'

export interface GameSourceInfo {
    key: 'storm' | 'heroic' | 'steam' | 'epic' | 'gog' | 'local'
    label: string
    icon: string | null
    isStormManaged: boolean
}

export function resolveGameSource(rawSource?: string | null): GameSourceInfo {
    const normalized = (rawSource ?? '').toLowerCase().trim()

    if (!normalized || normalized === 'local' || normalized === 'storm') {
        return {
            key: 'storm',
            label: 'Storm Launcher',
            icon: stormLogo,
            isStormManaged: true,
        }
    }

    // Приоритет лаунчера над магазином (например, heroic (gog) -> Heroic)
    if (normalized.includes('heroic')) {
        return {
            key: 'heroic',
            label: 'Heroic Games Launcher',
            icon: heroicLogo,
            isStormManaged: false,
        }
    }

    if (normalized.includes('steam')) {
        return {
            key: 'steam',
            label: 'Steam',
            icon: steamLogo,
            isStormManaged: false,
        }
    }

    if (normalized.includes('epic')) {
        return {
            key: 'epic',
            label: 'Epic Games',
            icon: epicLogo,
            isStormManaged: false,
        }
    }

    if (normalized.includes('gog')) {
        return {
            key: 'gog',
            label: 'GOG',
            icon: gogLogo,
            isStormManaged: false,
        }
    }

    return {
        key: 'local',
        label: rawSource?.trim() || 'Локальная игра',
        icon: null,
        isStormManaged: true,
    }
}

export function resolveGameSourceFilter(rawSource?: string | null): GameSourceFilter {
    const { key } = resolveGameSource(rawSource)
    if (key === 'steam' || key === 'epic' || key === 'heroic') {
        return key
    }
    return 'local'
}

export function matchesGameSourceFilter(
    rawSource: string | null | undefined,
    sources: Record<GameSourceFilter, boolean>
): boolean {
    return sources[resolveGameSourceFilter(rawSource)]
}