export interface Game {
    id: string
    title: string
    executablePath: string
    cover: string | null
    installed: boolean
    source?: string
    externalId?: string
    size?: number
    lastPlayed?: number
}

export interface LibraryGame extends Game {
    isFavorite: boolean
}

export type GroupingMode = 'separate-favorites' | 'flat'
export type SortBy = 'title' | 'playtime' | 'added'
export type GameSourceFilter = 'steam' | 'epic' | 'heroic' | 'local'

export type CardSizeMode = 'default' | 'large'

export interface LibraryPersonalizationSettings {
    cardSize: CardSizeMode
    showLauncherMarks: boolean
    showFavoriteMarks: boolean
    showPlayOnHover: boolean
}

export const DEFAULT_LIBRARY_PERSONALIZATION: LibraryPersonalizationSettings = {
    cardSize: 'default',
    showLauncherMarks: true,
    showFavoriteMarks: false,
    showPlayOnHover: false,
}

export interface LibraryFilterSettings {
    grouping: GroupingMode
    sortBy: SortBy
    sources: Record<GameSourceFilter, boolean>
}

export const DEFAULT_LIBRARY_FILTERS: LibraryFilterSettings = {
    grouping: 'separate-favorites',
    sortBy: 'title',
    sources: {
        steam: true,
        epic: true,
        heroic: true,
        local: true,
    },
}