import { ref, computed } from 'vue'
import { invoke } from '@tauri-apps/api/core'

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
}

const games = ref<Game[]>([])
const isLoading = ref(false)
const error = ref<string | null>(null)
let inflightPromise: Promise<Game[]> | null = null

function normalizeGame(game: Game, fallbackSource: string): Game {
    return {
        ...game,
        source: game.source ?? fallbackSource,
        cover: game.cover ?? null,
    }
}

export function useGames() {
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

    return {
        games,
        gamesCount,
        isLoading,
        error,
        fetchGames,
        getGameById,
    }
}