import { createRouter, createWebHistory } from 'vue-router'
import BingoView from '../views/BingoView.vue'
import AmidaView from '../views/AmidaView.vue'
import EntryView from '../views/EntryView.vue'

const router = createRouter({
    history: createWebHistory(import.meta.env.BASE_URL),
    routes: [
        {
            path: '/',
            name: 'bingo',
            component: BingoView
        },
        {
            path: '/amida',
            name: 'amida',
            component: AmidaView
        },
        {
            path: '/amida/result',
            name: 'amida-result',
            component: AmidaView
        },
        {
            // スマホ用の名前入力ページ。誤ってビンゴを引かないよう、ナビゲーションバーを出さない
            path: '/entry',
            name: 'entry',
            component: EntryView,
            meta: { hideNav: true }
        }
    ]
})

export default router
