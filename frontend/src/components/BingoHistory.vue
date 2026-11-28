<script setup lang="ts">
defineProps<{
    history: number[]
}>()
</script>

<template>
    <div class="history">
        <h3>History</h3>
        <div class="history-list">
            <span v-for="num in history" :key="num" class="history-item">{{ num }}</span>
        </div>
    </div>
</template>

<style scoped>
.history {
    background: var(--color-panel);
    border: 1px solid var(--color-panel-border);
    padding: 10px;
    border-radius: 15px;
    width: 86%;
    min-height: 140px;
}

.history h3 {
    margin-top: 0;
    text-align: center;
    color: var(--color-gold);
    text-shadow: 1px 1px 2px rgba(0, 0, 0, 0.4);
}

.history-list {
    display: flex;
    flex-wrap: wrap;
    gap: 10px;
    justify-content: center;
}

.history-item {
    background: white;
    color: var(--color-on-gold);
    width: 100px;
    height: 100px;
    border-radius: 50%;
    display: flex;
    align-items: center;
    justify-content: center;
    font-weight: bold;
    font-size: 3.5rem;
    box-shadow: 0 2px 5px rgba(0, 0, 0, 0.2);
}
</style>
