<script setup lang="ts">
import { computed, onMounted, ref, watch } from 'vue'
import { useBingoGame } from '../composables/useBingoGame'
import { useAmida, useAmidaAutoRefresh } from '../composables/useAmida'
import BingoDisplay from '../components/BingoDisplay.vue'
import BingoControls from '../components/BingoControls.vue'
import BingoHistory from '../components/BingoHistory.vue'
import AmidaNameInputs from '../components/AmidaNameInputs.vue'
import FitStage from '../components/FitStage.vue'
import { useDrawShortcuts } from '../composables/useDrawShortcuts'

// この大きさで画面を作り、実際の画面 (プロジェクターなど) に合わせて拡大・縮小する
// (1920×1080 の画面から、上のナビゲーションバーを除いた大きさ)
const STAGE_WIDTH = 1920
const STAGE_HEIGHT = 1020

const {
    currentNumber,
    displayText,
    history,
    isSpinning,
    seed,
    spin,
    resetGame,
    restoreState,
    isSoundEnabled,
    maxNumber
} = useBingoGame()

// スペース・Enter・PageDown・→・マウスの「進む」ボタンでも抽選できる
useDrawShortcuts(() => spin())

const { items, prizeCount, isLoading: isAmidaLoading, error: amidaError, fetchAmida, refreshAmida, updateGuest } = useAmida()
const showAmidaSettings = ref(false)
// スマホで入力された名前を、設定パネルを開いている間は定期的に取り込む
useAmidaAutoRefresh(() => showAmidaSettings.value)
watch(showAmidaSettings, (shown) => {
    if (shown) refreshAmida()
})

onMounted(() => {
    // 再読み込みしても、サーバーに残っている履歴から続きを表示する
    restoreState()
    fetchAmida()
})

// 1人分だけ保存する (スマホで入力した、ほかの参加者の名前を上書きしない)
const updateItem = async (index: number, value: string) => {
    await updateGuest(index, value)
}

// 左パネルに ceil(n/2) 個、右パネルに残りを表示する
const leftCount = computed(() => Math.ceil(prizeCount.value / 2))
const leftIndices = computed(() =>
    Array.from({ length: leftCount.value }, (_, k) => k))
const rightIndices = computed(() =>
    Array.from({ length: prizeCount.value - leftCount.value }, (_, k) => leftCount.value + k))
</script>

<template>
    <FitStage :width="STAGE_WIDTH" :height="STAGE_HEIGHT">
    <div class="bingo-view">
        <button class="settings-toggle" @click="showAmidaSettings = !showAmidaSettings">
            {{ showAmidaSettings ? 'Hide Settings' : 'Show Settings' }}
        </button>
        <h1 class="title deco-title">Christmas Bingo</h1>

        <div class="main-section">
            <!-- 左パネル (前半の参加者) -->
            <div class="side-panel left" v-if="showAmidaSettings">
                <p v-if="prizeCount === 0" class="panel-message">
                    {{ isAmidaLoading ? '読み込み中…' : `設定を読み込めませんでした: ${amidaError ?? '不明なエラー'}` }}
                </p>
                <AmidaNameInputs :indices="leftIndices" :items="items" @update="updateItem" />
            </div>

            <div class="center-display">
                <BingoDisplay :display-text="displayText" :current-number="currentNumber" :is-spinning="isSpinning"
                    @spin="spin" />
            </div>

            <!-- 右パネル (後半の参加者) -->
            <div class="side-panel right" v-if="showAmidaSettings">
                <AmidaNameInputs :indices="rightIndices" :items="items" @update="updateItem" />
            </div>
        </div>

        <div class="bottom-section">
            <BingoHistory :history="history" :max-number="maxNumber" style="margin: auto;" />
            <BingoControls :is-spinning="isSpinning" v-model:is-sound-enabled="isSoundEnabled" @reset="resetGame" />
        </div>

        <!-- ゲストに見せるのは、seeds.txt に書いた数字列 (内部のハッシュではない) -->
        <div v-if="seed" class="seed-display">Seed: {{ seed }}</div>
    </div>
    </FitStage>
</template>

<style scoped>
.bingo-view {
    display: flex;
    flex-direction: column;
    align-items: center;
    height: 100%;
    width: 100%;
    position: relative;
    z-index: 1;
    padding-top: 16px;
    box-sizing: border-box;
}

.settings-toggle {
    position: absolute;
    top: 20px;
    right: 20px;
    background: var(--color-panel-strong);
    border: 1px solid rgba(var(--color-gold-rgb), 0.5);
    color: var(--color-gold);
    padding: 8px 15px;
    border-radius: 5px;
    cursor: pointer;
    z-index: 10;
    font-family: inherit;
    transition: all 0.3s ease;
}

.settings-toggle:hover {
    background: var(--color-panel-strong-hover);
    border-color: var(--color-gold);
}

.title {
    font-size: 3rem;
    color: var(--color-gold);
    /* Gold */
    text-shadow: 2px 2px 4px rgba(0, 0, 0, 0.5);
    margin-bottom: 12px;
    font-family: var(--font-title);
    font-weight: 700;
    letter-spacing: 0.08em;
    margin-block-start: 0;
}

.main-section {
    display: flex;
    justify-content: center;
    align-items: center;
    width: 100%;
    gap: 160px;
}

.side-panel {
    width: 310px;
    display: flex;
    flex-direction: column;
    /* safe: 入りきらないときは上から並べる (center のままだと先頭の A がスクロールしても見えなくなる) */
    justify-content: safe center;
    padding: 25px;
    box-sizing: border-box;
    /* 数字の丸と同じ高さまで。人数が多いときはパネルの中でスクロールする */
    max-height: 500px;
    overflow-y: auto;
    background: var(--color-panel);
    border: 1px solid var(--color-panel-border);
    border-radius: 15px;
}

.center-display {
    display: flex;
    justify-content: center;
    align-items: center;
}

.bottom-section {
    display: flex;
    flex-direction: column;
    align-items: center;
    width: 100%;
    gap: 10px;
    flex: 1;
}

.panel-message {
    text-align: center;
    color: rgba(255, 255, 255, 0.8);
    font-size: 1.2rem;
}

.seed-display {
    position: absolute;
    bottom: 35px;
    right: 10px;
    font-size: 1.5rem;
    /* 明るい背景でも読めるように、白を濃くして影を付ける */
    color: rgba(255, 255, 255, 0.85);
    text-shadow: 1px 1px 2px rgba(0, 0, 0, 0.4);
    font-variant-numeric: tabular-nums;
    max-width: 340px;
    text-align: right;
    overflow-wrap: anywhere;
}
</style>
