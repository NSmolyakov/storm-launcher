export type GamePlatform = 'windows' | 'linux'
export type GameInstallStatus = 'installed' | 'installing' | 'not_installed'
export type AddGameMode = 'installer' | 'unpacked'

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
    platform?: GamePlatform
    compatibilityLayer?: string
    launchArgs?: string
    description?: string
    installStatus?: GameInstallStatus
    installerPath?: string
    discoveredExes?: string[]
    installPath?: string
    playTime?: number
    launchOptions?: string
    developer?: string
    publisher?: string
    version?: string
}

export interface AddCustomGameInput {
    mode?: AddGameMode
    title: string
    executablePath?: string
    installerPath?: string
    platform: GamePlatform
    compatibilityLayer?: string
    description?: string
    cover?: string | null
    isFavorite?: boolean
}

export interface InstallGameResult {
    success: boolean
    executablePath?: string | null
    discoveredExes: string[]
    cancelledOrEmpty: boolean
    message?: string | null
}

export interface LibraryGame extends Game {
    isFavorite: boolean
}

export type GroupingMode = 'separate-favorites' | 'flat'
export type SortBy = 'title' | 'playtime' | 'added'
export type GameSourceFilter = 'steam' | 'epic' | 'heroic' | 'local'
export type LibraryTab = 'all' | 'favorites'

export interface LibraryGamesGroups {
    shouldSeparateFavorites: boolean
    favorites: LibraryGame[]
    others: LibraryGame[]
}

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