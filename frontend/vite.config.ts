/// <reference types="vitest" />
import { defineConfig } from 'vitest/config'
import vue from '@vitejs/plugin-vue'

// https://vite.dev/config/
export default defineConfig({
    plugins: [vue()],
    server: {
        // 同じ LAN の別の端末から開発サーバーを開けるようにする
        host: true,
        // /api はバックエンドに転送する (ブラウザから見ると同じオリジンなので CORS が不要)
        proxy: { '/api': 'http://localhost:3000' },
    },
    test: {
        environment: 'jsdom',
    },
})
