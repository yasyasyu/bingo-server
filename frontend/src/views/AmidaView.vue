<script setup lang="ts">
import { onMounted, ref, watch } from 'vue'
import { useRouter, useRoute } from 'vue-router'
import { useAmida, useAmidaAutoRefresh } from '../composables/useAmida'
import { useAmidaGame } from '../composables/useAmidaGame'
import AmidaSetup from '../components/AmidaSetup.vue'
import AmidaBoard from '../components/AmidaBoard.vue'
import FitStage from '../components/FitStage.vue'
import { useNotice } from '../composables/useNotice'

const router = useRouter()
const route = useRoute()
const { items, prizeCount, isConfigured, isLoading, error, seed, fetchAmida, updateGuest, fetchResults } = useAmida()
// 設定画面を開いている間は、スマホで入力された名前を定期的に取り込む
useAmidaAutoRefresh(() => route.path === '/amida')
const {
    horizontalLines,
    bottomPrizes,
    initGame,
    generateAmida,
    calculatePrizes
} = useAmidaGame()
const { notify } = useNotice()

// 設定画面はこの大きさで作り、実際の画面 (プロジェクターなど) に合わせて拡大・縮小する
const STAGE_WIDTH = 1920
const STAGE_HEIGHT = 1020

// Setup Mode State
const inputItems = ref<string[]>([])

onMounted(async () => {
    await fetchAmida()
    initGame(prizeCount.value)

    inputItems.value = [...items.value]
    if (isConfigured.value) {
        if (route.path === '/amida/result') {
            generateAmida()
            await updatePrizes()
        }
    } else {
        if (route.path === '/amida/result') {
            router.replace('/amida')
        }
    }
})

// サーバーの名前が変わったら (この端末での保存・スマホでの入力) 入力欄に反映する
watch(items, (newItems) => {
    inputItems.value = [...newItems]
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

/** 参加者1人分の名前を保存する (スマホで入力した、ほかの参加者の名前を上書きしない) */
const saveGuest = async (index: number, name: string) => {
    await updateGuest(index, name)
}

const handleSubmit = async () => {
    // まだ保存していない欄だけを保存する
    for (const [i, name] of inputItems.value.entries()) {
        if (name !== items.value[i]) {
            if (!(await updateGuest(i, name))) return
        }
    }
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
        <!-- スマホなど狭い画面では、スマホ用の入力ページへ案内する -->
        <RouterLink v-if="route.path === '/amida'" to="/entry" class="mobile-entry-link">
            スマホで名前を入力する場合はこちら
        </RouterLink>

        <!-- Setup Mode (画面の大きさに合わせて拡大・縮小する) -->
        <FitStage v-if="route.path === '/amida'" :width="STAGE_WIDTH" :height="STAGE_HEIGHT">
            <div class="setup-stage">
                <h1 class="title deco-title">Amidakuji</h1>

                <!-- 設定を読み込むまでは入力欄を出さない (景品数はサーバーの設定で決まる) -->
                <div v-if="prizeCount === 0" class="status-message">
                    {{ isLoading ? '読み込み中…' : `設定を読み込めませんでした: ${error ?? '不明なエラー'}` }}
                </div>
                <AmidaSetup v-else v-model:items="inputItems" :is-loading="isLoading" @save-guest="saveGuest"
                    @start="handleSubmit" />
            </div>
        </FitStage>

        <!-- Game Mode -->
        <div v-else-if="prizeCount === 0" class="status-message">
            {{ isLoading ? '読み込み中…' : `設定を読み込めませんでした: ${error ?? '不明なエラー'}` }}
        </div>
        <AmidaBoard v-else :horizontal-lines="horizontalLines" :bottom-prizes="bottomPrizes" />

        <!-- ゲストに見せるのは、seeds.txt に書いた数字列 (内部のハッシュではない) -->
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

.setup-stage {
    position: relative;
    display: flex;
    flex-direction: column;
    align-items: center;
    justify-content: center;
    width: 100%;
    height: 100%;
}

.title {
    padding-top: 20px;
    font-size: 3rem;
    color: var(--color-gold);
    position: absolute;
    top: 0;
    text-shadow: 2px 2px 4px rgba(0, 0, 0, 0.5);
    font-family: var(--font-title);
    font-weight: 700;
    letter-spacing: 0.08em;
    margin-block-start: 0;
}

.mobile-entry-link {
    display: none;
}

@media (max-width: 700px) {
    .mobile-entry-link {
        display: block;
        position: absolute;
        top: 90px;
        z-index: 5;
        padding: 12px 18px;
        border-radius: 10px;
        background: var(--color-gold);
        color: var(--color-on-gold);
        font-weight: bold;
        text-decoration: none;
    }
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
    /* 明るい背景でも読めるように、白を濃くして影を付ける */
    color: rgba(255, 255, 255, 0.85);
    text-shadow: 1px 1px 2px rgba(0, 0, 0, 0.4);
    font-variant-numeric: tabular-nums;
    max-width: 40vw;
    text-align: right;
    overflow-wrap: anywhere;
}
</style>
