import { ref, computed } from 'vue'
import { invoke } from '@tauri-apps/api/core'
import { useLibraryFilters } from '@/composables/library'
import { matchesGameSourceFilter } from '@/utils/gameSource'
import type {
    AddCustomGameInput,
    Game,
    GroupingMode,
    LibraryFilterSettings,
    LibraryGame,
    LibraryGamesGroups,
    LibraryTab,
    SortBy,
} from '@/types/library'

export type { Game, LibraryGame }

const FAVORITES_STORAGE_KEY = 'storm_favorite_game_ids'
const CUSTOM_GAMES_STORAGE_KEY = 'storm_custom_games'
const GAME_SETTINGS_STORAGE_KEY = 'storm_game_launch_settings'

interface StoredGameLaunchSettings {
    compatibilityLayer?: string
    launchArgs?: string
}

const games = ref<LibraryGame[]>([])
const isLoading = ref(false)
const error = ref<string | null>(null)
let inflightPromise: Promise<LibraryGame[]> | null = null

function loadFavoriteIds(): Set<string> {
    try {
        const raw = localStorage.getItem(FAVORITES_STORAGE_KEY)
        if (!raw) return new Set()
        const parsed = JSON.parse(raw)
        return Array.isArray(parsed) ? new Set(parsed.filter((x): x is string => typeof x === 'string')) : new Set()
    } catch {
        return new Set()
    }
}

function saveFavoriteIds(ids: Set<string>) {
    try {
        localStorage.setItem(FAVORITES_STORAGE_KEY, JSON.stringify([...ids]))
    } catch (err) {
        console.error('Не удалось сохранить список избранного:', err)
    }
}

function isValidStoredGame(item: unknown): item is Game {
    if (!item || typeof item !== 'object') return false
    const record = item as Record<string, unknown>
    return (
        typeof record.id === 'string' &&
        record.id.trim().length > 0 &&
        typeof record.title === 'string' &&
        record.title.trim().length > 0 &&
        typeof record.executablePath === 'string' &&
        record.executablePath.trim().length > 0
    )
}

function loadCustomGames(): Game[] {
    try {
        const raw = localStorage.getItem(CUSTOM_GAMES_STORAGE_KEY)
        if (!raw) return []
        const parsed = JSON.parse(raw)
        return Array.isArray(parsed) ? parsed.filter(isValidStoredGame) : []
    } catch {
        return []
    }
}

function saveCustomGames(list: readonly Game[]) {
    try {
        localStorage.setItem(CUSTOM_GAMES_STORAGE_KEY, JSON.stringify(list))
    } catch (err) {
        console.error('Не удалось сохранить добавленные игры:', err)
    }
}

function loadGameLaunchSettings(): Record<string, StoredGameLaunchSettings> {
    try {
        const raw = localStorage.getItem(GAME_SETTINGS_STORAGE_KEY)
        if (!raw) return {}
        const parsed = JSON.parse(raw)
        if (!parsed || typeof parsed !== 'object' || Array.isArray(parsed)) return {}
        const result: Record<string, StoredGameLaunchSettings> = {}
        for (const [id, entry] of Object.entries(parsed)) {
            if (!id || !entry || typeof entry !== 'object') continue
            const record = entry as Record<string, unknown>
            const compatibilityLayer =
                typeof record.compatibilityLayer === 'string' && record.compatibilityLayer.trim()
                    ? record.compatibilityLayer.trim()
                    : undefined
            const launchArgs =
                typeof record.launchArgs === 'string' && record.launchArgs.trim()
                    ? record.launchArgs.trim()
                    : undefined
            if (compatibilityLayer !== undefined || launchArgs !== undefined) {
                result[id] = { compatibilityLayer, launchArgs }
            }
        }
        return result
    } catch {
        return {}
    }
}

function saveGameLaunchSettings(settingsMap: Record<string, StoredGameLaunchSettings>) {
    try {
        localStorage.setItem(GAME_SETTINGS_STORAGE_KEY, JSON.stringify(settingsMap))
    } catch (err) {
        console.error('Не удалось сохранить настройки запуска игр:', err)
    }
}

async function ensureCustomCoverScope(list: readonly Game[]) {
    const coverPaths = list
        .map((game) => game.cover)
        .filter(
            (cover): cover is string =>
                typeof cover === 'string' &&
                cover.trim().length > 0 &&
                !cover.startsWith('data:') &&
                !cover.startsWith('blob:') &&
                !cover.startsWith('http://') &&
                !cover.startsWith('https://') &&
                !cover.startsWith('asset://')
        )

    if (coverPaths.length === 0) return

    try {
        await invoke('allow_asset_files', { paths: coverPaths })
    } catch {
        // Игнорируем вне среды Tauri (например, в dev-браузере)
    }
}

const favoriteIds = ref<Set<string>>(loadFavoriteIds())
const customGames = ref<Game[]>(loadCustomGames())
const gameLaunchSettings = ref<Record<string, StoredGameLaunchSettings>>(loadGameLaunchSettings())

function normalizeGame(game: Game, fallbackSource: string): LibraryGame {
    const storedSettings = gameLaunchSettings.value[game.id]
    return {
        ...game,
        source: game.source ?? fallbackSource,
        cover: game.cover ?? null,
        compatibilityLayer: storedSettings?.compatibilityLayer ?? game.compatibilityLayer,
        launchArgs: storedSettings?.launchArgs ?? game.launchArgs,
        isFavorite: favoriteIds.value.has(game.id),
    }
}

function compareGames(a: LibraryGame, b: LibraryGame, sortBy: SortBy): number {
    if (sortBy === 'added') {
        return (b.lastPlayed ?? 0) - (a.lastPlayed ?? 0) || a.title.localeCompare(b.title)
    }
    // 'title' и временный фолбэк для 'playtime' до появления поля времени в игре
    return a.title.localeCompare(b.title)
}

function filterAndSortGames(
    sourceGames: readonly LibraryGame[],
    tab: LibraryTab,
    query: string,
    settings: LibraryFilterSettings
): LibraryGame[] {
    const normalizedQuery = query.trim().toLowerCase()

    const filtered = sourceGames.filter((game) => {
        if (tab === 'favorites' && !game.isFavorite) {
            return false
        }
        if (!matchesGameSourceFilter(game.source, settings.sources)) {
            return false
        }
        if (normalizedQuery && !game.title.toLowerCase().includes(normalizedQuery)) {
            return false
        }
        return true
    })

    return [...filtered].sort((a, b) => compareGames(a, b, settings.sortBy))
}

function groupLibraryGames(
    sourceGames: readonly LibraryGame[],
    tab: LibraryTab,
    grouping: GroupingMode
): LibraryGamesGroups {
    const favorites: LibraryGame[] = []
    const others: LibraryGame[] = []

    for (const game of sourceGames) {
        if (game.isFavorite) {
            favorites.push(game)
        } else {
            others.push(game)
        }
    }

    const shouldSeparateFavorites =
        tab === 'all' &&
        grouping === 'separate-favorites' &&
        favorites.length > 0

    return {
        shouldSeparateFavorites,
        favorites,
        others,
    }
}

const { filterSettings, searchQuery, activeTab } = useLibraryFilters()

const gamesCount = computed(() => games.value.length)
const favoritesCount = computed(() =>
    games.value.filter((game) => game.isFavorite).length
)
const filteredGames = computed<LibraryGame[]>(() =>
    filterAndSortGames(games.value, activeTab.value, searchQuery.value, filterSettings.value)
)
const groupedGames = computed<LibraryGamesGroups>(() =>
    groupLibraryGames(filteredGames.value, activeTab.value, filterSettings.value.grouping)
)

export function useGames() {
    const toggleFavorite = (gameId: string) => {
        if (!gameId) return
        const next = new Set(favoriteIds.value)
        if (next.has(gameId)) {
            next.delete(gameId)
        } else {
            next.add(gameId)
        }
        favoriteIds.value = next
        saveFavoriteIds(next)

        games.value = games.value.map((game) =>
            game.id === gameId ? { ...game, isFavorite: next.has(game.id) } : game
        )
    }

    const isFavorite = (gameId: string): boolean => {
        return favoriteIds.value.has(gameId)
    }

    const fetchGames = async (force = false): Promise<LibraryGame[]> => {
        if (!force && games.value.length > 0) {
            return games.value
        }

        if (inflightPromise) {
            return inflightPromise
        }

        isLoading.value = true
        error.value = null

        inflightPromise = (async () => {
            try {
                await ensureCustomCoverScope(customGames.value)

                const [localRes, steamRes, heroicRes] = await Promise.allSettled([
                    invoke<Game[]>('get_library_games'),
                    invoke<Game[]>('get_steam_games'),
                    invoke<Game[]>('get_heroic_games'),
                ])
                const merged: LibraryGame[] = []
                const seenIds = new Set<string>()

                for (const item of customGames.value) {
                    const normalized = normalizeGame(item, 'local')
                    if (!seenIds.has(normalized.id)) {
                        seenIds.add(normalized.id)
                        merged.push(normalized)
                    }
                }

                if (localRes.status === 'fulfilled') {
                    for (const item of localRes.value) {
                        const normalized = normalizeGame(item, 'local')
                        if (!seenIds.has(normalized.id)) {
                            seenIds.add(normalized.id)
                            merged.push(normalized)
                        }
                    }
                } else {
                    console.error('Ошибка при загрузке локальной библиотеки:', localRes.reason)
                }

                if (steamRes.status === 'fulfilled') {
                    for (const item of steamRes.value) {
                        const normalized = normalizeGame(item, 'steam')
                        if (!seenIds.has(normalized.id)) {
                            seenIds.add(normalized.id)
                            merged.push(normalized)
                        }
                    }
                } else {
                    console.error('Ошибка при загрузке библиотеки Steam:', steamRes.reason)
                }

                if (heroicRes.status === 'fulfilled') {
                    for (const item of heroicRes.value) {
                        const normalized = normalizeGame(item, 'heroic')
                        if (!seenIds.has(normalized.id)) {
                            seenIds.add(normalized.id)
                            merged.push(normalized)
                        }
                    }
                } else {
                    console.error('Ошибка при загрузке библиотеки Heroic:', heroicRes.reason)
                }

                if (
                    merged.length === 0 &&
                    localRes.status === 'rejected' &&
                    steamRes.status === 'rejected' &&
                    heroicRes.status === 'rejected'
                ) {
                    error.value = 'Не удалось загрузить библиотеки игр'
                }

                games.value = merged
                return merged
            } catch (err) {
                const message = err instanceof Error ? err.message : String(err)
                error.value = message
                console.error('Ошибка при загрузке библиотеки игр:', err)
                return []
            } finally {
                isLoading.value = false
                inflightPromise = null
            }
        })()

        return inflightPromise
    }

    const addCustomGame = (input: AddCustomGameInput): LibraryGame => {
        const title = input.title.trim()
        const executablePath = input.executablePath.trim()
        const id = `custom_${Date.now()}_${Math.random().toString(36).slice(2, 7)}`

        const newGame: Game = {
            id,
            title,
            executablePath,
            cover: input.cover?.trim() || null,
            installed: true,
            source: 'local',
            platform: input.platform,
            compatibilityLayer:
                input.platform === 'windows' && input.compatibilityLayer?.trim()
                    ? input.compatibilityLayer.trim()
                    : undefined,
            description: input.description?.trim() || undefined,
        }

        customGames.value = [newGame, ...customGames.value]
        saveCustomGames(customGames.value)

        if (input.isFavorite) {
            const nextFavorites = new Set(favoriteIds.value)
            nextFavorites.add(id)
            favoriteIds.value = nextFavorites
            saveFavoriteIds(nextFavorites)
        }

        if (newGame.compatibilityLayer) {
            const nextSettings = {
                ...gameLaunchSettings.value,
                [id]: {
                    ...gameLaunchSettings.value[id],
                    compatibilityLayer: newGame.compatibilityLayer,
                },
            }
            gameLaunchSettings.value = nextSettings
            saveGameLaunchSettings(nextSettings)
        }

        const normalized = normalizeGame(newGame, 'local')
        games.value = [normalized, ...games.value]
        return normalized
    }

    const updateGameSettings = (
        gameId: string,
        settings: { compatibilityLayer?: string; launchArgs?: string }
    ) => {
        if (!gameId) return

        const existing = gameLaunchSettings.value[gameId] ?? {}
        const nextLayer =
            settings.compatibilityLayer !== undefined
                ? settings.compatibilityLayer.trim() || undefined
                : existing.compatibilityLayer
        const nextArgs =
            settings.launchArgs !== undefined
                ? settings.launchArgs.trim() || undefined
                : existing.launchArgs

        const nextMap = { ...gameLaunchSettings.value }
        if (nextLayer === undefined && nextArgs === undefined) {
            delete nextMap[gameId]
        } else {
            nextMap[gameId] = {
                compatibilityLayer: nextLayer,
                launchArgs: nextArgs,
            }
        }
        gameLaunchSettings.value = nextMap
        saveGameLaunchSettings(nextMap)

        games.value = games.value.map((game) =>
            game.id === gameId
                ? {
                      ...game,
                      compatibilityLayer: nextLayer,
                      launchArgs: nextArgs,
                  }
                : game
        )

        const customIndex = customGames.value.findIndex((g) => g.id === gameId)
        if (customIndex !== -1) {
            customGames.value = customGames.value.map((g) =>
                g.id === gameId
                    ? {
                          ...g,
                          compatibilityLayer: nextLayer,
                          launchArgs: nextArgs,
                      }
                    : g
            )
            saveCustomGames(customGames.value)
        }
    }

    const getGameById = (id: string | undefined | null): LibraryGame | undefined => {
        if (!id) return undefined
        const decodedId = decodeURIComponent(id)
        return games.value.find((game) => game.id === id || game.id === decodedId)
    }

    return {
        games,
        gamesCount,
        favoritesCount,
        filteredGames,
        groupedGames,
        isLoading,
        error,
        fetchGames,
        addCustomGame,
        updateGameSettings,
        getGameById,
        toggleFavorite,
        isFavorite,
    }
}