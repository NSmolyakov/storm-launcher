import { createRouter, createWebHistory } from 'vue-router'
import LibraryView from '../views/LibraryView.vue'

const router = createRouter({
    history: createWebHistory(),
    routes: [
        {
            path: '/',
            name: 'library',
            component: LibraryView
        },
        {
            path: '/downloads',
            name: 'downloads',
            // Временный компонент-заглушка для загрузок
            component: { template: '<div style="padding: 24px; color: var(--color-text-primary);"><h2>Загрузки</h2><p>Здесь будет очередь скачивания.</p></div>' }
        },
        {
            path: '/settings',
            name: 'settings',
            // Временный компонент-заглушка для настроек
            component: { template: '<div style="padding: 24px; color: var(--color-text-primary);"><h2>Настройки</h2><p>Глобальные параметры лаунчера.</p></div>' }
        }
    ]
})

export default router