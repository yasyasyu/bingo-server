import { describe, it, expect } from 'vitest'
import { formatSeed } from './seed'

describe('formatSeed', () => {
    it('64 桁のシードは先頭 12 桁だけにする', () => {
        const seed = 'a'.repeat(12) + 'b'.repeat(52)
        expect(formatSeed(seed)).toBe('aaaaaaaaaaaa…')
    })

    it('短い値はそのまま', () => {
        expect(formatSeed('1234')).toBe('1234')
    })
})
