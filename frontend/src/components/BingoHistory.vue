<script setup lang="ts">
import { computed } from 'vue'
import { boardLayout } from '../utils/bingoBoard'

/**
 * これまでに出た数字 (出た順)
 *
 * 枠の大きさは、最初から maxNumber 個がちょうど入る大きさにしておく。
 * 数字が増えても枠の大きさが変わらないので、全部出し切っても画面からはみ出さない。
 * 最後に出た数字は赤く表示する。
 */
const props = defineProps<{
    history: number[]
    maxNumber: number
}>()

// 数字を並べられる広さ (BingoView の 1920×1020 の画面で、数字の丸の下に収まる大きさ)
const AREA_WIDTH = 1200
const AREA_HEIGHT = 330
const MAX_CELL = 84
// マスの間のすき間 (px)
const GAP = 6

const layout = computed(() => boardLayout(props.maxNumber, AREA_WIDTH, AREA_HEIGHT, MAX_CELL))
const itemSize = computed(() => layout.value.cell - GAP)
// maxNumber 個がちょうど入る枠の大きさ
const listWidth = computed(() => layout.value.columns * layout.value.cell - GAP)
const listHeight = computed(() => layout.value.rows * layout.value.cell - GAP)
</script>

<template>
    <div class="history">
        <h3>History <span class="count">{{ history.length }} / {{ maxNumber }}</span></h3>
        <div class="history-list" :style="{
            width: `${listWidth}px`,
            height: `${listHeight}px`,
            gap: `${GAP}px`,
            fontSize: `${Math.round(itemSize * 0.48)}px`,
        }">
            <span v-for="(num, i) in history" :key="num" class="history-item"
                :class="{ latest: i === history.length - 1 }"
                :style="{ width: `${itemSize}px`, height: `${itemSize}px` }">{{ num }}</span>
        </div>
    </div>
</template>

<style scoped>
.history {
    background: var(--color-panel);
    border: 1px solid var(--color-panel-border);
    padding: 8px 20px 14px;
    border-radius: 15px;
}

.history h3 {
    margin: 0 0 8px;
    text-align: center;
    color: var(--color-gold);
    text-shadow: 1px 1px 2px rgba(0, 0, 0, 0.4);
    font-size: 1.2rem;
}

.history .count {
    margin-left: 0.6em;
    color: rgba(255, 255, 255, 0.85);
    font-variant-numeric: tabular-nums;
}

/* 出た順に左上から並べる */
.history-list {
    display: flex;
    flex-wrap: wrap;
    align-content: flex-start;
}

.history-item {
    border-radius: 50%;
    display: flex;
    align-items: center;
    justify-content: center;
    font-weight: bold;
    font-variant-numeric: tabular-nums;
    background: white;
    color: var(--color-on-gold);
    box-shadow: 0 2px 5px rgba(0, 0, 0, 0.2);
    transition: background 0.4s, color 0.4s, transform 0.4s;
}

/* 最後に出た数字 */
.history-item.latest {
    background: var(--color-red);
    color: white;
    transform: scale(1.12);
    box-shadow: 0 0 0 3px var(--color-gold), 0 2px 8px rgba(0, 0, 0, 0.3);
}
</style>
