<script setup lang="ts">
import { computed, onMounted, ref, watch } from 'vue'
import { useAmida, useAmidaAutoRefresh } from '../composables/useAmida'
import { useConnection } from '../composables/useConnection'
import { getLabel } from '../utils/label'

/**
 * スマホ用の名前入力ページ (/entry)
 *
 * ビンゴが揃ったゲストの名前を、司会者などがスマホから入力するためのページです。
 * - 1人分ずつ保存するので、PC で入力した名前を上書きしない
 * - PC やほかのスマホで入力された名前も数秒で取り込む
 * - 誤ってビンゴを引かないよう、ビンゴ画面へのリンクは出さない
 */

type SaveStatus = 'saving' | 'saved' | 'error'

const { items, prizeCount, isLoading, error, fetchAmida, updateGuest } = useAmida()
const { isConnected } = useConnection()
useAmidaAutoRefresh()

const inputs = ref<string[]>([])
const status = ref<Record<number, SaveStatus>>({})
// 入力中の欄。自動更新で取り込むときも、この欄だけは書き換えない
const focusedIndex = ref<number | null>(null)
const inputRefs = ref<HTMLInputElement[]>([])

const filledCount = computed(() => items.value.filter(s => s.trim() !== '').length)

onMounted(async () => {
    await fetchAmida()
    inputs.value = [...items.value]
})

watch(items, (newItems) => {
    inputs.value = newItems.map((v, i) =>
        i === focusedIndex.value ? (inputs.value[i] ?? v) : v)
})

const save = async (index: number) => {
    const name = (inputs.value[index] ?? '').trim()
    inputs.value[index] = name
    if (name === items.value[index]) return
    status.value = { ...status.value, [index]: 'saving' }
    const ok = await updateGuest(index, name)
    status.value = { ...status.value, [index]: ok ? 'saved' : 'error' }
}

const handleFocus = (index: number) => {
    focusedIndex.value = index
}

const handleBlur = async (index: number) => {
    focusedIndex.value = null
    await save(index)
}

/**
 * Enter で次の欄へ移る (移るときに blur で保存される)
 *
 * 日本語入力の変換を確定する Enter では移らない (変換途中の文字が次の欄に入ったり、
 * 確定前の文字で保存されたりするのを防ぐ)。
 */
const handleEnter = (e: KeyboardEvent, index: number) => {
    if (e.isComposing || e.keyCode === 229) return
    e.preventDefault()
    const next = inputRefs.value[index + 1]
    if (next) next.focus()
    else inputRefs.value[index]?.blur()
}

const statusText = (index: number) => {
    switch (status.value[index]) {
        case 'saving': return '保存中…'
        case 'saved': return '✓ 保存済み'
        case 'error': return '保存できませんでした'
        default: return ''
    }
}
</script>

<template>
    <div class="entry-view">
        <header class="entry-header">
            <h1 class="deco-title">あみだくじ 名前入力</h1>
            <p v-if="prizeCount > 0" class="progress">{{ filledCount }} / {{ prizeCount }} 人 入力済み</p>
        </header>

        <p v-if="!isConnected" class="banner error">● サーバーに接続できません。PC の backend.exe と、テザリングの接続を確認してください</p>

        <p v-if="prizeCount === 0" class="banner">
            {{ isLoading ? '読み込み中…' : `設定を読み込めませんでした: ${error ?? '不明なエラー'}` }}
        </p>

        <ol v-else class="entry-list">
            <li v-for="(_, index) in inputs" :key="index" class="entry-row"
                :class="{ filled: (items[index] ?? '').trim() !== '' }">
                <span class="label">{{ getLabel(index) }}</span>
                <div class="field">
                    <input :ref="(el) => { if (el) inputRefs[index] = el as HTMLInputElement }"
                        v-model="inputs[index]" type="text" enterkeyhint="next" autocomplete="off"
                        :placeholder="`${getLabel(index)} の名前`" @focus="handleFocus(index)"
                        @blur="handleBlur(index)" @keydown.enter="handleEnter($event, index)" />
                    <span class="status" :class="status[index]">{{ statusText(index) }}</span>
                </div>
            </li>
        </ol>

        <p class="note">入力した名前は、欄を離れたときに自動で保存されます。PC の画面にも数秒で反映されます。</p>
    </div>
</template>

<style scoped>
.entry-view {
    position: relative;
    z-index: 1;
    height: 100%;
    overflow-y: auto;
    -webkit-overflow-scrolling: touch;
    box-sizing: border-box;
    padding: 16px 16px 40px;
    /* 外側のレイアウトは中身の幅に合わせて広がるので、画面の幅に収める */
    width: 100vw;
    max-width: 640px;
    margin: 0 auto;
}

.entry-header h1 {
    font-size: 1.5rem;
    color: var(--color-gold);
    margin: 4px 0;
    text-shadow: 1px 1px 2px rgba(0, 0, 0, 0.5);
}

/* スマホの幅でも1行に収まるように、見出しの飾りの線を短くする */
.entry-header h1.deco-title {
    white-space: nowrap;
}

.entry-header h1.deco-title::before,
.entry-header h1.deco-title::after {
    width: 1.2em;
}

.progress {
    margin: 0 0 12px;
    font-size: 1.1rem;
    color: rgba(255, 255, 255, 0.85);
}

.banner {
    background: var(--color-panel);
    border-radius: 10px;
    padding: 12px;
    font-size: 1rem;
}

.banner.error {
    background: rgba(var(--color-red-rgb), 0.9);
    font-weight: bold;
}

.entry-list {
    list-style: none;
    margin: 0;
    padding: 0;
    display: flex;
    flex-direction: column;
    gap: 10px;
}

.entry-row {
    display: flex;
    align-items: center;
    gap: 12px;
    background: var(--color-panel);
    border-radius: 12px;
    padding: 10px 12px;
    border: 2px solid transparent;
}

.entry-row.filled {
    border-color: rgba(var(--color-gold-rgb), 0.6);
}

.label {
    flex: none;
    width: 44px;
    height: 44px;
    border-radius: 50%;
    background: var(--color-gold);
    color: var(--color-on-gold);
    font-weight: bold;
    font-size: 1.5rem;
    display: flex;
    align-items: center;
    justify-content: center;
}

.field {
    flex: 1;
    min-width: 0;
    display: flex;
    flex-direction: column;
    gap: 2px;
}

.field input {
    width: 100%;
    box-sizing: border-box;
    padding: 12px;
    border-radius: 8px;
    border: 2px solid rgba(var(--color-gold-rgb), 0.3);
    background: rgba(255, 255, 255, 0.95);
    color: #333;
    /* 16px 未満だと iPhone で入力時に画面が拡大されてしまう */
    font-size: 1.1rem;
    font-weight: bold;
}

.field input:focus {
    outline: none;
    border-color: var(--color-gold);
}

.status {
    min-height: 1.2em;
    font-size: 0.85rem;
    color: rgba(255, 255, 255, 0.7);
}

.status.saved {
    color: #9be79b;
}

.status.error {
    color: #ff8fa0;
    font-weight: bold;
}

.note {
    margin-top: 16px;
    font-size: 0.9rem;
    color: rgba(255, 255, 255, 0.7);
}
</style>
