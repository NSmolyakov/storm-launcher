import { createRouter, createWebHistory } from 'vue-router'
import LibraryView from '../views/LibraryView.vue'
import GameView from "../views/GameView.vue";
import DownloadsView from "../views/DownloadsView.vue";
import SettingsView from "../views/SettingsView.vue";

const router = createRouter({
    history: createWebHistory(),
    routes: [
        {
            path: '/',
            redirect: '/library' // При открытии приложения сразу перенаправляем на /library
        },
        {
            path: '/library',
            name: 'library',
            component: LibraryView
        },
        {
            path: '/game/:id',
            name: 'game-detail',
            component: GameView
        },
        {
            path: '/downloads',
            name: 'downloads',
            component: DownloadsView
        },
        {
            path: '/settings',
            name: 'settings',
            component: SettingsView
        }
    ]
})

export default router