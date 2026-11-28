<script setup lang="ts">
/**
 * 背景に降る雪
 *
 * 文字の「❄」ではなく、ぼかした白い丸で描く (柔らかく見えるように)。
 * 大きさ・速さ・濃さは1粒ずつ変えて、奥行きが出るようにする。
 */
const FLAKE_COUNT = 60

interface Flake {
    left: number
    size: number
    duration: number
    delay: number
    opacity: number
    drift: number
}

const random = (min: number, max: number) => min + Math.random() * (max - min)

// 最初に1回だけ決める (再描画で位置が変わらないように)
const flakes: Flake[] = Array.from({ length: FLAKE_COUNT }, () => {
    const size = random(3, 9)
    return {
        left: random(0, 100),
        size,
        // 大きい (手前の) 粒ほど速く落ちる
        duration: random(9, 14) - size * 0.5,
        delay: -random(0, 14),
        opacity: random(0.35, 0.9),
        drift: random(-40, 40),
    }
})
</script>

<template>
    <div class="snow-container" aria-hidden="true">
        <div v-for="(f, i) in flakes" :key="i" class="snowflake" :style="{
            left: `${f.left}%`,
            width: `${f.size}px`,
            height: `${f.size}px`,
            opacity: f.opacity,
            animationDuration: `${f.duration}s`,
            animationDelay: `${f.delay}s`,
            '--drift': `${f.drift}px`,
        }" />
    </div>
</template>

<style scoped>
.snow-container {
    position: fixed;
    top: 0;
    left: 0;
    width: 100%;
    height: 100%;
    pointer-events: none;
    z-index: 0;
    overflow: hidden;
}

.snowflake {
    position: absolute;
    top: -20px;
    border-radius: 50%;
    background: radial-gradient(circle, #fff 0%, rgba(255, 255, 255, 0.85) 45%, rgba(255, 255, 255, 0) 100%);
    filter: blur(0.5px);
    animation-name: fall;
    animation-timing-function: linear;
    animation-iteration-count: infinite;
}

@keyframes fall {
    0% {
        transform: translate(0, 0);
    }

    50% {
        transform: translate(var(--drift), 50vh);
    }

    100% {
        transform: translate(0, 105vh);
    }
}
</style>
