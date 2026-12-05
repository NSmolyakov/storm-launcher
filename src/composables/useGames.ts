import { ref, computed } from 'vue'
import { invoke } from '@tauri-apps/api/core'

const FAVORITES_STORAGE_KEY = 'storm_favorite_game_ids'

export interface Game {
    id: string
    title: string
    executable_path: string
    cover: string | null
    installed: boolean
    source?: 'local' | 'steam' | string
    externalId?: string
    size?: number
    lastPlayed?: number
    isFavorite?: boolean
}

const games = ref<Game[]>([])
const isLoading = ref(false)
const error = ref<string | null>(null)
let inflightPromise: Promise<Game[]> | null = null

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

function normalizeGame(game: Game, fallbackSource: string): Game {
    return {
        ...game,
        source: game.source ?? fallbackSource,
        cover: game.cover ?? null,
        isFavorite: favoriteIds.value.has(game.id),
    }
}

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

    const fetchGames = async (force = false): Promise<Game[]> => {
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
                const merged: Game[] = []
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

    const getGameById = (id: string | undefined | null): Game | undefined => {
        if (!id) return undefined
        const decodedId = decodeURIComponent(id)
        return games.value.find((game) => game.id === id || game.id === decodedId)
    }

    const gamesCount = computed(() => games.value.length)
    const favoritesCount = computed(() =>
        games.value.filter((game) => Boolean(game.isFavorite)).length
    )

    return {
        games,
        gamesCount,
        favoritesCount,
        isLoading,
        error,
        fetchGames,
        getGameById,
        toggleFavorite,
        isFavorite,
    }
}