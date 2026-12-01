export type GroupingMode = 'separate-favorites' | 'flat'
export type SortBy = 'title' | 'playtime' | 'added'
export type GameSourceFilter = 'steam' | 'epic' | 'heroic' | 'local'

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