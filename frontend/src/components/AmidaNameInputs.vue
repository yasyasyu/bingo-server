<script setup lang="ts">
import { getLabel } from '../utils/label'

defineProps<{
    /** 表示する参加者の添字 */
    indices: number[]
    /** 参加者名の一覧 (全件) */
    items: string[]
}>()

const emit = defineEmits<{
    (e: 'update', index: number, value: string): void
}>()

const onChange = (index: number, e: Event) => {
    emit('update', index, (e.target as HTMLInputElement).value)
}
</script>

<template>
    <div v-for="idx in indices" :key="idx" class="amida-item">
        <label>{{ getLabel(idx) }}</label>
        <input :value="items[idx]" @change="(e) => onChange(idx, e)" placeholder="Name..." />
    </div>
</template>

<style scoped>
.amida-item {
    margin-bottom: 20px;
    display: flex;
    flex-direction: column;
    align-items: center;
    gap: 8px;
}

.amida-item:last-child {
    margin-bottom: 0;
}

.amida-item label {
    font-weight: bold;
    font-size: 2rem;
    color: var(--color-gold);
    text-shadow: 1px 1px 2px rgba(0, 0, 0, 0.5);
}

.amida-item input {
    padding: 12px;
    border-radius: 8px;
    border: 2px solid rgba(var(--color-gold-rgb), 0.3);
    background: rgba(255, 255, 255, 0.9);
    width: 100%;
    text-align: center;
    font-size: 1.4rem;
    font-weight: bold;
    color: #333;
}

.amida-item input:focus {
    outline: none;
    border-color: var(--color-gold);
    box-shadow: 0 0 10px rgba(var(--color-gold-rgb), 0.5);
}
</style>
