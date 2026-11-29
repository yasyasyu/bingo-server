<script setup lang="ts">
const props = defineProps<{
    displayText: string | number
    currentNumber: number | null
    isSpinning: boolean
}>()

defineEmits<{
    (e: 'spin'): void
}>()

const isNumber = () => typeof props.displayText === 'number'
// 3桁の数字 (max_number が 100 以上のとき) は、丸からはみ出さないように小さくする
const isThreeDigits = () => typeof props.displayText === 'number' && props.displayText >= 100
const shouldAnimate = () => !props.isSpinning && props.currentNumber !== null
</script>

<template>
    <button class="display-area" @click="$emit('spin')" :disabled="isSpinning">
        <div :class="{
            'number-display': isNumber(),
            'three-digits': isThreeDigits(),
            'text-display': !isNumber(),
            'pop': shouldAnimate()
        }">
            {{ displayText }}
        </div>
    </button>
</template>

<style scoped>
.display-area {
    background: rgba(255, 255, 255, 0.1);
    border-radius: 50%;
    width: 500px;
    height: 500px;
    display: flex;
    align-items: center;
    justify-content: center;
    border: 10px solid var(--color-red);
    /* Christmas Red */
    box-shadow: 0 0 30px rgba(var(--color-red-rgb), 0.5);
    margin-bottom: 16px;
    background-image: radial-gradient(circle, #fff 0%, #eee 100%);
}

.number-display {
    /* Montserrat は字幅が広いので、円からはみ出さない大きさにする */
    font-size: 18rem;
    font-weight: bold;
    letter-spacing: -0.03em;
    font-variant-numeric: tabular-nums;
    color: var(--color-red);
}

.number-display.three-digits {
    font-size: 13rem;
}

.text-display {
    font-size: 5.5rem;
    font-weight: bold;
    color: var(--color-red);
    text-shadow: 2px 2px 2px #fff;
}

.pop {
    animation: pop 0.75s cubic-bezier(.05, .81, .41, 1);
}

@keyframes pop {
    0% {
        transform: scale(0.5);
        opacity: 0;
    }

    50% {
        transform: scale(1.4);
        opacity: 1;
    }

    100% {
        transform: scale(1);
        opacity: 1;
    }
}

button:disabled {
    /* opacity: 0.6; */
    cursor: not-allowed;
}
</style>
