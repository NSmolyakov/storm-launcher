import { ref } from 'vue'
import {
    DEFAULT_LIBRARY_FILTERS,
    DEFAULT_LIBRARY_PERSONALIZATION,
    type LibraryFilterSettings,
    type LibraryPersonalizationSettings,
    type LibraryTab,
} from '@/types/library'

const isFiltersDrawerOpen = ref(false)
const isPersonalizationDrawerOpen = ref(false)
const isAddGameModalOpen = ref(false)
const searchQuery = ref('')
const activeTab = ref<LibraryTab>('all')

const filterSettings = ref<LibraryFilterSettings>({
    ...DEFAULT_LIBRARY_FILTERS,
    sources: { ...DEFAULT_LIBRARY_FILTERS.sources },
})

const personalizationSettings = ref<LibraryPersonalizationSettings>({
    ...DEFAULT_LIBRARY_PERSONALIZATION,
})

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