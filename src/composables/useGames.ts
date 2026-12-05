import { ref, computed } from 'vue'
import { invoke } from '@tauri-apps/api/core'
import { useLibraryFilters } from '@/composables/library'
import { matchesGameSourceFilter } from '@/utils/gameSource'
import type {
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

const favoriteIds = ref<Set<string>>(loadFavoriteIds())

function normalizeGame(game: Game, fallbackSource: string): LibraryGame {
    return {
        ...game,
        source: game.source ?? fallbackSource,
        cover: game.cover ?? null,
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
                const [localRes, steamRes, heroicRes] = await Promise.allSettled([
                    invoke<Game[]>('get_library_games'),
                    invoke<Game[]>('get_steam_games'),
                    invoke<Game[]>('get_heroic_games'),
                ])
                const merged: LibraryGame[] = []
                const seenIds = new Set<string>()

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
        getGameById,
        toggleFavorite,
        isFavorite,
    }
}