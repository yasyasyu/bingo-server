<script setup lang="ts">
import { useNotice } from '../composables/useNotice'

// App.vue に1つだけ置く。画面の上部中央に通知を表示する
const { notices, dismiss } = useNotice()
</script>

<template>
    <div class="notice-area" aria-live="polite">
        <TransitionGroup name="notice">
            <div v-for="n in notices" :key="n.id" class="notice" :class="n.type" role="alert" @click="dismiss(n.id)">
                {{ n.text }}
            </div>
        </TransitionGroup>
    </div>
</template>

<style scoped>
.notice-area {
    position: fixed;
    top: 60px;
    left: 50%;
    transform: translateX(-50%);
    display: flex;
    flex-direction: column;
    align-items: center;
    gap: 10px;
    z-index: 100;
    pointer-events: none;
}

.notice {
    pointer-events: auto;
    cursor: pointer;
    padding: 14px 28px;
    border-radius: 10px;
    font-size: 1.3rem;
    font-weight: bold;
    color: white;
    box-shadow: 0 4px 16px rgba(0, 0, 0, 0.4);
    max-width: 80vw;
    text-align: center;
}

.notice.error {
    background: rgba(var(--color-red-rgb), 0.95);
    border: 2px solid #ffb3c1;
}

.notice.info {
    background: rgba(26, 71, 42, 0.95);
    border: 2px solid var(--color-gold);
}

.notice-enter-active,
.notice-leave-active {
    transition: all 0.3s ease;
}

.notice-enter-from,
.notice-leave-to {
    opacity: 0;
    transform: translateY(-20px);
}
</style>
