import { defineConfig } from 'vite'
import vue from '@vitejs/plugin-vue'
import { fileURLToPath, URL } from 'node:url' // Стандартный модуль Node.js для путей

// https://vitejs.dev/config/
export default defineConfig({
    plugins: [vue()],
    resolve: {
        alias: {
            // Настраиваем алиас @ на папку src
            '@': fileURLToPath(new URL('./src', import.meta.url))
        }
    },
    // Дополнительные настройки для Tauri (если они там уже есть, оставь их)
    clearScreen: false,
    server: {
        port: 1420,
        strictPort: true,
    },
    build: {
        assetsInlineLimit: 0,
    },
})