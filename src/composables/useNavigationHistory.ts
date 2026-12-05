import { computed, ref } from 'vue'
import { START_LOCATION, useRouter, type Router } from 'vue-router'

const historyStack = ref<string[]>([])
const currentIndex = ref(-1)

let initializedRouter: Router | null = null
let pendingDelta = 0
let isPopstate = false
let popstateListenerAttached = false

function attachRouterListeners(router: Router) {
    if (initializedRouter === router) {
        return
    }
    initializedRouter = router

    // Seed if the composable initializes after the initial route has already resolved
    const currentRoute = router.currentRoute.value
    if (
        currentIndex.value === -1 &&
        currentRoute !== START_LOCATION &&
        currentRoute.matched.length > 0
    ) {
        historyStack.value = [currentRoute.fullPath]
        currentIndex.value = 0
    }

    if (typeof window !== 'undefined' && !popstateListenerAttached) {
        popstateListenerAttached = true
        window.addEventListener('popstate', () => {
            if (pendingDelta === 0) {
                isPopstate = true
            }
        })
    }

    router.afterEach((to, from, failure) => {
        if (failure) {
            pendingDelta = 0
            isPopstate = false
            return
        }

        // Collapse the initial redirect (e.g. / -> /library) into the root entry
        if (from === START_LOCATION || from.matched.length === 0 || currentIndex.value === -1) {
            historyStack.value = [to.fullPath]
            currentIndex.value = 0
            pendingDelta = 0
            isPopstate = false
            return
        }

        if (pendingDelta !== 0) {
            const targetIndex = currentIndex.value + pendingDelta
            pendingDelta = 0
            isPopstate = false
            if (targetIndex >= 0 && targetIndex < historyStack.value.length) {
                currentIndex.value = targetIndex
            }
            return
        }

        if (isPopstate) {
            isPopstate = false
            if (currentIndex.value > 0 && historyStack.value[currentIndex.value - 1] === to.fullPath) {
                currentIndex.value -= 1
                return
            }
            if (
                currentIndex.value < historyStack.value.length - 1 &&
                historyStack.value[currentIndex.value + 1] === to.fullPath
            ) {
                currentIndex.value += 1
                return
            }
        }

        if (historyStack.value[currentIndex.value] === to.fullPath) {
            return
        }

        // New forward navigation clears any stale forward stack
        historyStack.value = [...historyStack.value.slice(0, currentIndex.value + 1), to.fullPath]
        currentIndex.value = historyStack.value.length - 1
    })
}

/**
 * Tracks in-app vue-router navigation history for Back / Forward controls.
 */
export function useNavigationHistory() {
    const router = useRouter()
    attachRouterListeners(router)

    const canGoBack = computed(() => currentIndex.value > 0)
    const canGoForward = computed(
        () => currentIndex.value >= 0 && currentIndex.value < historyStack.value.length - 1
    )

    function goBack() {
        if (!canGoBack.value || pendingDelta !== 0) return
        pendingDelta = -1
        router.back()
    }

    function goForward() {
        if (!canGoForward.value || pendingDelta !== 0) return
        pendingDelta = 1
        router.forward()
    }

    return {
        canGoBack,
        canGoForward,
        goBack,
        goForward,
    }
}
