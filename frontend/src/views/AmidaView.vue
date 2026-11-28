<script setup lang="ts">
import { onMounted, ref, watch } from 'vue'
import { useRouter, useRoute } from 'vue-router'
import { useAmida } from '../composables/useAmida'
import { useAmidaGame } from '../composables/useAmidaGame'
import AmidaSetup from '../components/AmidaSetup.vue'
import AmidaBoard from '../components/AmidaBoard.vue'
import { useNotice } from '../composables/useNotice'

const router = useRouter()
const route = useRoute()
const { items, prizeCount, isConfigured, isLoading, error, seed, fetchAmida, setupAmida, fetchResults } = useAmida()
const {
    horizontalLines,
    bottomPrizes,
    initGame,
    generateAmida,
    calculatePrizes
} = useAmidaGame()
const { notify } = useNotice()

// Setup Mode State
const inputItems = ref<string[]>([])

onMounted(async () => {
    await fetchAmida()
    initGame(prizeCount.value)

    if (isConfigured.value) {
        inputItems.value = [...items.value]
        if (route.path === '/amida/result') {
            generateAmida()
            await updatePrizes()
        }
    } else {
        inputItems.value = new Array(prizeCount.value).fill('')
        if (route.path === '/amida/result') {
            router.replace('/amida')
        }
    }
})

// 画面遷移時の処理
watch(() => route.path, async (newPath) => {
    if (newPath === '/amida/result') {
        if (!isConfigured.value) {
            router.replace('/amida')
            return
        }
        if (horizontalLines.value.length === 0) {
            generateAmida()
        }
        await updatePrizes()
    }
})

const saveInput = async () => {
    await setupAmida(inputItems.value)
}

const handleSubmit = async () => {
    await saveInput()
    const results = await fetchResults()
    if (results) {
        router.push('/amida/result')
    } else {
        // 未入力の参加者がいるときは、サーバーのメッセージ (例: 「未入力の参加者があります: C, F」) を出す
        notify(error.value ?? '全員の名前を入力してから開始してください')
    }
}

/**
 * サーバーから結果を取得して、ゴール地点の名前を決める
 *
 * 結果を取得できない (未入力の参加者がいるなど) ときは設定画面に戻る
 */
const updatePrizes = async () => {
    const results = await fetchResults()
    if (results) {
        calculatePrizes(results)
    } else {
        if (error.value) notify(error.value)
        router.replace('/amida')
    }
}

</script>

<template>
    <div class="amida-container">
        <h1 class="title" v-if="route.path === '/amida'">🎅 Amidakuji 🎅</h1>

        <!-- 設定を読み込むまでは入力欄を出さない (景品数はサーバーの設定で決まる) -->
        <div v-if="prizeCount === 0" class="status-message">
            {{ isLoading ? '読み込み中…' : `設定を読み込めませんでした: ${error ?? '不明なエラー'}` }}
        </div>

        <!-- Setup Mode -->
        <AmidaSetup v-else-if="route.path === '/amida'" v-model:items="inputItems" :is-loading="isLoading"
            @save="saveInput" @start="handleSubmit" />

        <!-- Game Mode -->
        <AmidaBoard v-else :horizontal-lines="horizontalLines" :bottom-prizes="bottomPrizes" />

        <div v-if="seed" class="seed-display">Seed: {{ seed }}</div>
    </div>
</template>

<style scoped>
.amida-container {
    display: flex;
    flex-direction: column;
    align-items: center;
    justify-content: center;
    height: 100%;
    width: 100%;
    position: relative;
    z-index: 1;
}

.title {
    padding-top: 20px;
    font-size: 3rem;
    color: #d4af37;
    position: absolute;
    top: 0;
    text-shadow: 2px 2px 4px rgba(0, 0, 0, 0.5);
    font-family: cursive;
    margin-block-start: 0;
}

.status-message {
    font-size: 2rem;
    color: rgba(255, 255, 255, 0.8);
}

.seed-display {
    position: absolute;
    bottom: 15px;
    right: 10px;
    font-size: 1.5rem;
    color: rgba(255, 255, 255, 0.5);
    font-family: monospace;
}
</style>
