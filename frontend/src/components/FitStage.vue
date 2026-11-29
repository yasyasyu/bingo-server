<script setup lang="ts">
import { onMounted, onUnmounted, ref } from 'vue'

/**
 * 決まった大きさ (width × height) で作った画面を、表示領域に収まるように拡大・縮小する
 *
 * 1920×1080 の PC でも、1280×720 のプロジェクターでも、同じ見た目で画面に収まるようにするために使う。
 * 中身は width × height の大きさのつもりで作ればよい。
 */
const props = defineProps<{
    /** 中身を作るときの幅 (px) */
    width: number
    /** 中身を作るときの高さ (px) */
    height: number
}>()

const fitRef = ref<HTMLElement | null>(null)
const scale = ref(1)
const offsetTop = ref(0)
let resizeObserver: ResizeObserver | null = null

const updateScale = () => {
    const fit = fitRef.value
    if (!fit || fit.clientWidth === 0 || fit.clientHeight === 0) return
    const s = Math.min(fit.clientWidth / props.width, fit.clientHeight / props.height)
    scale.value = s > 0 ? s : 1
    // 縦に余るときは上下の真ん中に置く
    offsetTop.value = Math.max(0, (fit.clientHeight - props.height * scale.value) / 2)
}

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
</script>

<template>
    <div ref="fitRef" class="fit-stage">
        <div class="stage" :style="{
            width: `${width}px`,
            height: `${height}px`,
            top: `${offsetTop}px`,
            transform: `translateX(-50%) scale(${scale})`,
        }">
            <slot />
        </div>
    </div>
</template>

<style scoped>
.fit-stage {
    position: relative;
    width: 100%;
    height: 100%;
    overflow: hidden;
}

.stage {
    position: absolute;
    left: 50%;
    transform-origin: top center;
}
</style>
