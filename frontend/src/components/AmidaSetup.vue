<script setup lang="ts">
import { computed, ref, watch } from 'vue'
import { getLabel } from '../utils/label'

const props = defineProps<{
    items: string[]
    isLoading: boolean
}>()

const emit = defineEmits<{
    (e: 'update:items', items: string[]): void
    /** 参加者1人分の名前を保存する */
    (e: 'save-guest', index: number, name: string): void
    (e: 'start'): void
}>()

const inputItems = ref<string[]>([...props.items])
// 入力中の欄。ほかの端末 (スマホなど) の入力を取り込むときも、この欄だけは書き換えない
const focusedIndex = ref<number | null>(null)

watch(() => props.items, (newItems) => {
    inputItems.value = newItems.map((v, i) =>
        i === focusedIndex.value ? (inputItems.value[i] ?? v) : v)
})

const handleFocus = (index: number) => {
    focusedIndex.value = index
}

const handleBlur = (index: number) => {
    focusedIndex.value = null
    const value = inputItems.value[index] ?? ''
    if (value !== props.items[index]) {
        emit('save-guest', index, value)
    }
}

// 1行に並べる最大の人数。多いときは何行かに分けて、各行の人数をそろえる (例: 11人 → 4・4・3)
const MAX_COLUMNS = 5
// 1人分の欄の幅の上限 (人数が少ないときに、欄が横に長くなりすぎないように)
const MAX_ITEM_WIDTH = 340
const columns = computed(() => {
    const n = Math.max(1, inputItems.value.length)
    const rows = Math.ceil(n / MAX_COLUMNS)
    return Math.ceil(n / rows)
})

const handleStart = () => {
    emit('update:items', inputItems.value)
    emit('start')
}
</script>

<template>
    <div class="setup-panel">
        <p class="description">誰がどのプレゼントを手にするのでしょうか？</p>
        <div class="inputs-container-grid" :style="{
            gridTemplateColumns: `repeat(${columns}, minmax(0, 1fr))`,
            maxWidth: `${columns * MAX_ITEM_WIDTH}px`,
        }">
            <div v-for="(_, index) in inputItems" :key="index" class="input-group">
                <label>{{ getLabel(index) }}</label>
                <input v-model="inputItems[index]" placeholder="Name..." @focus="handleFocus(index)"
                    @blur="handleBlur(index)" />
            </div>
        </div>
        <button @click="handleStart" :disabled="isLoading" class="start-btn">
            Start Game
        </button>
    </div>
</template>

<style scoped>
.setup-panel {
    background: var(--color-panel-strong);
    border: 1px solid var(--color-panel-border);
    padding: 50px 50px;
    border-radius: 15px;
    text-align: center;
    max-width: 1800px;
    width: 90%;
}

.description {
    color: rgba(255, 255, 255, 0.8);
    font-size: 2.2rem;
    margin: 20px 0 40px 0;
}

/* 「A [名前]」を何行かに並べる (名前が途中で切れないように、1人分の欄を広くとる) */
.inputs-container-grid {
    display: grid;
    column-gap: 36px;
    row-gap: 22px;
    margin: 0 auto 50px;
    width: 100%;
}

.input-group {
    display: flex;
    align-items: center;
    gap: 14px;
    min-width: 0;
}

.input-group label {
    flex: none;
    width: 1.3em;
    font-weight: bold;
    font-size: 2.5rem;
    color: var(--color-gold);
}

.input-group input {
    flex: 1;
    min-width: 0;
    box-sizing: border-box;
    padding: 10px 14px;
    border-radius: 10px;
    border: none;
    height: 66px;
    text-align: center;
    font-size: 1.6rem;
}

.start-btn {
    padding: 20px 60px;
    font-size: 3rem;
    background: var(--color-gold);
    border: none;
    border-radius: 35px;
    cursor: pointer;
    font-weight: bold;
    color: var(--color-on-gold);
    transition: transform 0.2s;
}

.start-btn:hover {
    transform: scale(1.05);
}

.start-btn:disabled {
    opacity: 0.6;
    cursor: not-allowed;
}
</style>
