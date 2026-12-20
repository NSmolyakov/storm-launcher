import { ref, watch } from 'vue'
import {
    DEFAULT_LIBRARY_FILTERS,
    DEFAULT_LIBRARY_PERSONALIZATION,
    type CardSizeMode,
    type LibraryFilterSettings,
    type LibraryPersonalizationSettings,
    type LibraryTab,
} from '@/types/library'

const PERSONALIZATION_STORAGE_KEY = 'storm_library_personalization'

function isCardSizeMode(value: unknown): value is CardSizeMode {
    return value === 'default' || value === 'large'
}

function loadPersonalizationSettings(): LibraryPersonalizationSettings {
    try {
        const raw = localStorage.getItem(PERSONALIZATION_STORAGE_KEY)
        if (!raw) return { ...DEFAULT_LIBRARY_PERSONALIZATION }
        const parsed: unknown = JSON.parse(raw)
        if (!parsed || typeof parsed !== 'object') {
            return { ...DEFAULT_LIBRARY_PERSONALIZATION }
        }
        const record = parsed as Record<string, unknown>
        return {
            cardSize: isCardSizeMode(record.cardSize)
                ? record.cardSize
                : DEFAULT_LIBRARY_PERSONALIZATION.cardSize,
            showLauncherMarks:
                typeof record.showLauncherMarks === 'boolean'
                    ? record.showLauncherMarks
                    : DEFAULT_LIBRARY_PERSONALIZATION.showLauncherMarks,
            showFavoriteMarks:
                typeof record.showFavoriteMarks === 'boolean'
                    ? record.showFavoriteMarks
                    : DEFAULT_LIBRARY_PERSONALIZATION.showFavoriteMarks,
            showPlayOnHover:
                typeof record.showPlayOnHover === 'boolean'
                    ? record.showPlayOnHover
                    : DEFAULT_LIBRARY_PERSONALIZATION.showPlayOnHover,
        }
    } catch {
        return { ...DEFAULT_LIBRARY_PERSONALIZATION }
    }
}

function savePersonalizationSettings(settings: LibraryPersonalizationSettings) {
    try {
        localStorage.setItem(PERSONALIZATION_STORAGE_KEY, JSON.stringify(settings))
    } catch (err) {
        console.error('Не удалось сохранить настройки персонализации:', err)
    }
}

const isFiltersDrawerOpen = ref(false)
const isPersonalizationDrawerOpen = ref(false)
const isAddGameModalOpen = ref(false)
const searchQuery = ref('')
const activeTab = ref<LibraryTab>('all')

const filterSettings = ref<LibraryFilterSettings>({
    ...DEFAULT_LIBRARY_FILTERS,
    sources: { ...DEFAULT_LIBRARY_FILTERS.sources },
})

const personalizationSettings = ref<LibraryPersonalizationSettings>(
    loadPersonalizationSettings()
)

watch(
    personalizationSettings,
    (next) => {
        savePersonalizationSettings(next)
    },
    { deep: true }
)

export function useLibraryFilters() {
    function openFiltersDrawer() {
        isFiltersDrawerOpen.value = true
    }

    function closeFiltersDrawer() {
        isFiltersDrawerOpen.value = false
    }

    function resetFilters() {
        filterSettings.value = {
            ...DEFAULT_LIBRARY_FILTERS,
            sources: { ...DEFAULT_LIBRARY_FILTERS.sources },
        }
    }

    return {
        isFiltersDrawerOpen,
        filterSettings,
        searchQuery,
        activeTab,
        openFiltersDrawer,
        closeFiltersDrawer,
        resetFilters,
    }
}

export function useLibraryPersonalization() {
    function openPersonalizationDrawer() {
        isPersonalizationDrawerOpen.value = true
    }

    function closePersonalizationDrawer() {
        isPersonalizationDrawerOpen.value = false
    }

    function resetPersonalization() {
        personalizationSettings.value = {
            ...DEFAULT_LIBRARY_PERSONALIZATION,
        }
    }

    return {
        isPersonalizationDrawerOpen,
        personalizationSettings,
        openPersonalizationDrawer,
        closePersonalizationDrawer,
        resetPersonalization,
    }
}

export function useAddGameModal() {
    function openAddGameModal() {
        isAddGameModalOpen.value = true
    }

    function closeAddGameModal() {
        isAddGameModalOpen.value = false
    }

    return {
        isAddGameModalOpen,
        openAddGameModal,
        closeAddGameModal,
    }
}