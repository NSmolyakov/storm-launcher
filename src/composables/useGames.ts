import { ref, computed } from 'vue'
import { invoke } from '@tauri-apps/api/core'

export interface Game {
    id: string
    title: string
    executable_path: string
    cover: string | null
    installed: boolean
}

// Состояние на уровне модуля — единый источник правды для экранов приложения
const games = ref<Game[]>([])
const isLoading = ref(false)
const error = ref<string | null>(null)
let inflightPromise: Promise<Game[]> | null = null

export function useGames() {
    const fetchGames = async (force = false): Promise<Game[]> => {
        // Если уже загружали и не требуется принудительное обновление — отдаём текущий список
        if (!force && games.value.length > 0) {
            return games.value
        }

        // Если запрос уже идёт прямо сейчас — ждём тот же промис, не дублируя вызов в Rust
        if (inflightPromise) {
            return inflightPromise
        }

        isLoading.value = true
        error.value = null

        inflightPromise = (async () => {
            try {
                const result = await invoke<Game[]>('get_library_games')
                games.value = result
                return result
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
        // Декодируем на случай пробелов или спецсимволов в пути/ID из URL (например, "Astral%20Nomad")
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