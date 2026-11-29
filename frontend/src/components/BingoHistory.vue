<script setup lang="ts">
import { computed } from 'vue'
import { boardLayout } from '../utils/bingoBoard'

/**
 * 1〜maxNumber の数字表
 *
 * 出た数字を白く、最後に出た数字を赤く表示する。
 * 数字が増えても大きさが変わらないので、画面からはみ出さない。
 */
const props = defineProps<{
    history: number[]
    maxNumber: number
}>()

// 数字表を置ける広さ (BingoView の 1920×1020 の画面で、数字の丸の下に収まる大きさ)
const AREA_WIDTH = 1200
const AREA_HEIGHT = 330
const MAX_CELL = 84
// マスの間のすき間 (px)
const GAP = 6

const layout = computed(() => boardLayout(props.maxNumber, AREA_WIDTH, AREA_HEIGHT, MAX_CELL))
const itemSize = computed(() => layout.value.cell - GAP)
const numbers = computed(() => Array.from({ length: props.maxNumber }, (_, i) => i + 1))
const drawn = computed(() => new Set(props.history))
const latest = computed(() => props.history[props.history.length - 1] ?? null)
</script>

<template>
    <div class="history">
        <h3>History <span class="count">{{ history.length }} / {{ maxNumber }}</span></h3>
        <div class="history-list" :style="{
            gridTemplateColumns: `repeat(${layout.columns}, ${itemSize}px)`,
            gridAutoRows: `${itemSize}px`,
            gap: `${GAP}px`,
            fontSize: `${Math.round(itemSize * 0.48)}px`,
        }">
            <span v-for="n in numbers" :key="n" class="history-item"
                :class="{ drawn: drawn.has(n), latest: n === latest }">{{ n }}</span>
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

.history-list {
    display: grid;
    justify-content: center;
}

.history-item {
    border-radius: 50%;
    display: flex;
    align-items: center;
    justify-content: center;
    font-weight: bold;
    font-variant-numeric: tabular-nums;
    /* まだ出ていない数字は薄く */
    background: rgba(255, 255, 255, 0.12);
    color: rgba(255, 255, 255, 0.45);
    transition: background 0.4s, color 0.4s, transform 0.4s;
}

.history-item.drawn {
    background: white;
    color: var(--color-on-gold);
    box-shadow: 0 2px 5px rgba(0, 0, 0, 0.2);
}

/* 最後に出た数字 */
.history-item.latest {
    background: var(--color-red);
    color: white;
    transform: scale(1.12);
    box-shadow: 0 0 0 3px var(--color-gold), 0 2px 8px rgba(0, 0, 0, 0.3);
}
</style>
