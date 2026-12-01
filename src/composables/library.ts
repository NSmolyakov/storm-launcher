import { ref } from 'vue'
import {
    DEFAULT_LIBRARY_FILTERS,
    type LibraryFilterSettings,
} from '@/types/library'

const isFiltersDrawerOpen = ref(false)

const filterSettings = ref<LibraryFilterSettings>({
    ...DEFAULT_LIBRARY_FILTERS,
    sources: { ...DEFAULT_LIBRARY_FILTERS.sources },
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
        openFiltersDrawer,
        closeFiltersDrawer,
        resetFilters,
    }
}