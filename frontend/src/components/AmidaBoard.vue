<script setup lang="ts">
import { ref, onMounted, onUnmounted, watch, nextTick, computed } from 'vue'
import type { HorizontalLine } from '../composables/useAmidaGame'
import { amidaLevelCount, fitNameFontSize } from '../utils/amida'
import { useDrumRoll } from '../composables/useDrumRoll'
import { useEffectsConfig } from '../composables/useEffectsConfig'

const props = defineProps<{
    horizontalLines: HorizontalLine[]
    bottomPrizes: string[]
}>()

const count = computed(() => props.bottomPrizes.length)

const canvasRef = ref<HTMLCanvasElement | null>(null)
const activeStartIndices = ref<Set<number>>(new Set())
const isAnimating = ref(false)
const lastResultIndices = ref<Set<number>>(new Set())
const revealedIndices = ref<Set<number>>(new Set())
const resultMap = ref<Map<number, number>>(new Map())
const usedStartIndices = ref<Set<number>>(new Set())
const isSoundEnabled = ref(true)

const { play: playDrum, stop: stopDrum, playCymbal } = useDrumRoll()
// 線を1区間伸ばす時間は config.toml の effects.amida_step_ms で調整する
const { amidaStepMs } = useEffectsConfig()

watch(isSoundEnabled, (enabled) => {
    if (!enabled) {
        stopDrum()
    }
})

// ボードの大きさ
// - 高さは固定 (番号ボタン + キャンバス 800px + 名前の欄)。表示できる高さに合わせて transform で縮める
//   (そのままだと高さが約 1110px あり、1080p の画面でも番号ボタンや名前が画面外に切れていた)
// - 幅は画面の縦横比に合わせて広げる。横長の画面でも左右に余白を残さず、縦線の間隔 (= 名前の欄) を広く取る
// transform で縮めるので、キャンバスの線と番号ボタン・名前の位置関係は崩れない。
const MIN_BOARD_WIDTH = 1400
const MAX_BOARD_WIDTH = 2600
// 画面の左右に残す余白の割合 (右下の Sound / RESET ボタンと名前が重ならないように)
const SIDE_MARGIN_RATIO = 0.1

const fitRef = ref<HTMLElement | null>(null)
const panelRef = ref<HTMLElement | null>(null)
const scale = ref(1)
const boardWidth = ref(MIN_BOARD_WIDTH)
let resizeObserver: ResizeObserver | null = null

const updateScale = () => {
    const fit = fitRef.value
    const panel = panelRef.value
    if (!fit || !panel || fit.clientWidth === 0 || panel.offsetHeight === 0) return
    // 高さに合わせた縮小率 (大きい画面では拡大しない。キャンバスがぼやけるため)
    const heightScale = Math.min(fit.clientHeight / panel.offsetHeight, 1)
    // その縮小率で、画面の幅いっぱいになるボードの幅
    const width = Math.round((fit.clientWidth * (1 - SIDE_MARGIN_RATIO)) / heightScale)
    boardWidth.value = Math.max(MIN_BOARD_WIDTH, Math.min(MAX_BOARD_WIDTH, width))
    // 狭い画面では幅で縮小率が決まる
    const s = Math.min(fit.clientWidth / boardWidth.value, heightScale)
    scale.value = s > 0 ? s : 1
}

// 幅が変わるとキャンバスが消えるので描き直す
watch(boardWidth, () => {
    nextTick(() => drawAmida())
})

onMounted(() => {
    updateScale()
    if (typeof ResizeObserver !== 'undefined' && fitRef.value) {
        resizeObserver = new ResizeObserver(updateScale)
        resizeObserver.observe(fitRef.value)
    }
})

onUnmounted(() => {
    resizeObserver?.disconnect()
})

// 名前の欄の幅。縦線の間隔より少し狭くして、隣の名前と重ならないようにする
const nameWidth = computed(() => boardWidth.value / (count.value + 1) - 8)
// 欄の左右の余白 (padding 5px × 2) を除いた幅に収める
const nameStyle = (name: string) => ({ fontSize: `${fitNameFontSize(name, nameWidth.value - 10)}px` })

// 横線の段数 (useAmidaGame と同じ計算)
const levelCount = computed(() => amidaLevelCount(count.value))

const drawAmida = () => {
    const canvas = canvasRef.value
    if (!canvas) return
    const ctx = canvas.getContext('2d')
    if (!ctx) return

    const width = canvas.width
    const height = canvas.height
    const lineSpacing = width / (count.value + 1)
    const startY = 50
    const endY = height - 50
    const levelHeight = (endY - startY) / levelCount.value

    ctx.clearRect(0, 0, width, height)

    // Draw Vertical Lines
    ctx.strokeStyle = 'white'
    ctx.lineWidth = 14
    ctx.lineCap = 'round'

    for (let i = 0; i < count.value; i++) {
        const x = lineSpacing * (i + 1)
        ctx.beginPath()
        ctx.moveTo(x, startY)
        ctx.lineTo(x, endY)
        ctx.stroke()
    }

    // Draw Horizontal Lines
    for (const line of props.horizontalLines) {
        const x1 = lineSpacing * (line.leftIndex + 1)
        const x2 = lineSpacing * (line.leftIndex + 2)
        const y = startY + (line.level + 0.5) * levelHeight

        ctx.beginPath()
        ctx.moveTo(x1, y)
        ctx.lineTo(x2, y)
        ctx.stroke()
    }
}

const animateSinglePath = async (ctx: CanvasRenderingContext2D, startIndex: number, color: string, offset: number, lineWidth: number): Promise<number | null> => {
    const canvas = canvasRef.value
    if (!canvas) return null
    const width = canvas.width
    const height = canvas.height
    const lineSpacing = width / (count.value + 1)
    const startY = 50
    const endY = height - 50
    const levelHeight = (endY - startY) / levelCount.value

    let currentXIndex = startIndex
    let currentY = startY

    for (let level = 0; level < levelCount.value; level++) {
        const nextY = startY + (level + 1) * levelHeight
        const midY = startY + (level + 0.5) * levelHeight

        // 1. Go down to mid of level
        await animateLine(ctx,
            lineSpacing * (currentXIndex + 1), currentY + offset,
            lineSpacing * (currentXIndex + 1), midY + offset,
            color, lineWidth
        )
        currentY = midY

        // 2. Check for horizontal line
        const hLine = props.horizontalLines.find(l => l.level === level && (l.leftIndex === currentXIndex || l.leftIndex === currentXIndex - 1))

        if (hLine) {
            // Cross over
            const targetXIndex = hLine.leftIndex === currentXIndex ? currentXIndex + 1 : currentXIndex - 1
            await animateLine(ctx,
                lineSpacing * (currentXIndex + 1), currentY + offset,
                lineSpacing * (targetXIndex + 1), currentY + offset,
                color, lineWidth
            )
            currentXIndex = targetXIndex
        }

        // 3. Go down to bottom of level
        await animateLine(ctx,
            lineSpacing * (currentXIndex + 1), currentY + offset,
            lineSpacing * (currentXIndex + 1), nextY + offset,
            color, lineWidth
        )
        currentY = nextY
    }

    // Final segment to bottom
    await animateLine(ctx,
        lineSpacing * (currentXIndex + 1), currentY + offset,
        lineSpacing * (currentXIndex + 1), endY + offset,
        color, lineWidth
    )

    return currentXIndex
}

const startAnimation = async (startIndex: number) => {
    if (isAnimating.value || usedStartIndices.value.has(startIndex)) return

    const remaining = []
    for (let i = 0; i < count.value; i++) {
        if (!usedStartIndices.value.has(i)) remaining.push(i)
    }

    const targets: number[] = []
    if (remaining.length === 2 && remaining.includes(startIndex)) {
        targets.push(...remaining)
    } else {
        targets.push(startIndex)
    }

    drawAmida()
    activeStartIndices.value.clear()
    targets.forEach(t => activeStartIndices.value.add(t))
    isAnimating.value = true
    lastResultIndices.value.clear()

    const canvas = canvasRef.value
    if (!canvas) return
    const ctx = canvas.getContext('2d')
    if (!ctx) return

    // Animation Loop
    // Colors: If 2 targets (last 2), use Red and Blue. Otherwise Red.
    const isDual = targets.length === 2
    const colors = isDual ? ['#ff0000', '#0000ff'] : ['#ff0000']
    const offsets = isDual ? [-2, 2] : [0]
    const lineWidths = isDual ? [6, 6] : [8]

    if (isSoundEnabled.value) {
        playDrum(isDual)
    }

    const promises = targets.map((idx, i) => animateSinglePath(ctx, idx, colors[i] || '#ff0000', offsets[i] || 0, lineWidths[i] || 5))
    const results = await Promise.all(promises)

    stopDrum()
    if (isSoundEnabled.value) {
        await new Promise(resolve => setTimeout(resolve, 500))
        playCymbal()
    }

    results.forEach((resIdx, i) => {
        const startIdx = targets[i]
        if (resIdx !== null && startIdx !== undefined) {
            revealedIndices.value.add(resIdx)
            resultMap.value.set(resIdx, startIdx)
            lastResultIndices.value.add(resIdx)
            usedStartIndices.value.add(startIdx)
        }
    })

    isAnimating.value = false
}

const animateLine = (ctx: CanvasRenderingContext2D, x1: number, y1: number, x2: number, y2: number, color: string, lineWidth: number): Promise<void> => {
    return new Promise(resolve => {
        const duration = amidaStepMs.value // ms per segment
        const startTime = performance.now()

        const animate = (time: number) => {
            const elapsed = time - startTime
            const progress = Math.min(elapsed / duration, 1)

            const currentX = x1 + (x2 - x1) * progress
            const currentY = y1 + (y2 - y1) * progress

            ctx.strokeStyle = color
            ctx.lineWidth = lineWidth
            ctx.beginPath()
            ctx.moveTo(x1, y1)
            ctx.lineTo(currentX, currentY)
            ctx.stroke()

            if (progress < 1) {
                requestAnimationFrame(animate)
            } else {
                resolve()
            }
        }
        requestAnimationFrame(animate)
    })
}
const clearResult = () => {
    lastResultIndices.value.clear()
    activeStartIndices.value.clear()
    revealedIndices.value.clear()
    resultMap.value.clear()
    usedStartIndices.value.clear()
    drawAmida()
}

watch(() => props.horizontalLines, () => {
    nextTick(() => drawAmida())
}, { deep: true })

watch(count, () => {
    nextTick(() => {
        drawAmida()
        updateScale()
    })
})

onMounted(() => {
    drawAmida()
})
const getLabel = (index: number) => `No${index + 1}`
</script>

<template>
    <div ref="fitRef" class="board-fit">
        <div ref="panelRef" class="game-panel"
            :style="{ width: `${boardWidth}px`, transform: `translateX(-50%) scale(${scale})` }">
            <div class="start-buttons">
                <button v-for="i in count" :key="i" @click="startAnimation(i - 1)"
                    :disabled="isAnimating || usedStartIndices.has(i - 1)" class="choice-btn"
                    :class="{ active: activeStartIndices.has(i - 1), used: usedStartIndices.has(i - 1) }"
                    :style="{ left: `${(i) * (100 / (count + 1))}%` }">
                    {{ getLabel(i - 1) }}
                </button>
            </div>

            <canvas ref="canvasRef" :width="boardWidth" height="800" class="amida-canvas"></canvas>

            <div class="results-row">
                <div v-for="i in count" :key="i" class="result-item" :class="{ highlight: lastResultIndices.has(i - 1) }"
                    :style="{ left: `${(i) * (100 / (count + 1))}%`, width: `${nameWidth}px` }">
                    <div v-if="resultMap.has(i - 1)" class="prize-number">
                        {{ getLabel(resultMap.get(i - 1)!) }}
                    </div>
                    <div class="guest-name"
                        :style="nameStyle(revealedIndices.has(i - 1) ? (bottomPrizes[i - 1] ?? '') : '???')">
                        {{ revealedIndices.has(i - 1) ? bottomPrizes[i - 1] : '???' }}
                    </div>
                </div>
            </div>

        </div>

        <div class="controls">
            <button @click="isSoundEnabled = !isSoundEnabled" class="control-btn"
                :style="{ opacity: isSoundEnabled ? 1 : 0.6 }">
                Sound: {{ isSoundEnabled ? 'ON' : 'OFF' }}
            </button>
            <button @click="clearResult" :disabled="isAnimating" class="control-btn">
                RESET
            </button>
        </div>
    </div>
</template>

<style scoped>
.board-fit {
    position: relative;
    width: 100%;
    height: 100%;
    overflow: hidden;
}

.game-panel {
    position: absolute;
    top: 0;
    left: 50%;
    transform-origin: top center;
    display: flex;
    flex-direction: column;
    align-items: center;
    width: 100%;
}

.start-buttons {
    position: relative;
    width: 100%;
    height: 80px;
    margin-top: 10px;
}

.choice-btn {
    position: absolute;
    transform: translateX(-50%);
    bottom: 0;
    min-width: 50px;
    width: 80px;
    height: auto;
    min-height: 50px;
    padding: 5px;
    border-radius: 5px;
    border: none;
    background: transparent;
    color: var(--color-gold);
    font-weight: bold;
    cursor: pointer;
    transition: all 0.3s;
    font-size: 1.5rem;
    word-break: break-word;
    display: flex;
    align-items: center;
    justify-content: center;
}

.choice-btn:hover {
    transform: translateX(-50%) scale(1.2);
    background: transparent;
    text-shadow: 0 0 10px rgba(var(--color-gold-rgb), 0.8);
}

.choice-btn.active {
    color: #ff0000;
    background: transparent;
    border-color: transparent;
    transform: translateX(-50%) scale(1.3);
}

.choice-btn.used {
    color: white;
    opacity: 0.8;
    transform: translateX(-50%) scale(1);
    text-shadow: none;
}

.amida-canvas {
    background: var(--color-board);
    border-radius: 10px;
    margin-bottom: 10px;
}

.results-row {
    position: relative;
    width: 100%;
    height: 200px;
    margin-top: 10px;
}

.result-item {
    position: absolute;
    transform: translateX(-50%);
    top: 0;
    box-sizing: border-box;
    text-align: center;
    font-size: 2.5rem;
    /* 日本語の名前は文字の途中ではなく、姓と名の間の空白で改行する。
       空白の無い長い名前だけ、欄の幅で折り返す */
    word-break: keep-all;
    overflow-wrap: anywhere;
    padding: 5px;
    border-radius: 5px;
    transition: background 0.3s;
    line-height: 1.0;
    color: white;
    z-index: 5;
}

.result-item.highlight {
    background: var(--color-gold);
    color: var(--color-on-gold);
    font-weight: bold;
    transform: translateX(-50%) scale(1.1);
}

.controls {
    display: flex;
    flex-direction: column;
    gap: 10px;
    margin-bottom: 30px;
    bottom: 10px;
    right: 5px;
    position: absolute;

}

.control-btn {
    padding: 5px 15px;
    font-size: 0.8 rem;
    border: none;
    border-radius: 50px;
    cursor: pointer;
    transition: transform 0.1s, box-shadow 0.1s;
    font-weight: bold;
    text-transform: uppercase;

    background: rgba(255, 255, 255, 0.2);
    color: white;
    border: 2px solid white;
}

.control-btn:active {
    transform: scale(0.95);
}

.control-btn:disabled {
    opacity: 0.6;
    cursor: not-allowed;
}

.prize-number {
    font-size: 1.5rem;
    color: var(--color-gold);
    /* margin-bottom: 5px; */
    font-weight: bold;
}

.result-item.highlight .prize-number {
    color: var(--color-on-gold);
}
</style>
