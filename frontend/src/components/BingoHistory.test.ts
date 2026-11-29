import { describe, it, expect } from 'vitest'
import { mount } from '@vue/test-utils'
import BingoHistory from './BingoHistory.vue'

describe('BingoHistory (出た数字)', () => {
    it('出た順に並べ、最後に出た数字に印を付ける', () => {
        const wrapper = mount(BingoHistory, { props: { history: [12, 3, 40], maxNumber: 75 } })
        expect(wrapper.findAll('.history-item').map(i => i.text())).toEqual(['12', '3', '40'])
        expect(wrapper.findAll('.history-item.latest').map(i => i.text())).toEqual(['40'])
        expect(wrapper.find('.count').text()).toBe('3 / 75')
    })

    it('枠の大きさは、出た数によらず maxNumber 個が入る大きさのまま', () => {
        const size = (history: number[]) => {
            const style = mount(BingoHistory, { props: { history, maxNumber: 75 } })
                .find('.history-list').attributes('style')
            return style?.match(/width: \d+px; height: \d+px/)?.[0]
        }
        const all = Array.from({ length: 75 }, (_, i) => i + 1)
        expect(size([])).toBeDefined()
        expect(size([])).toBe(size([5]))
        expect(size([])).toBe(size(all))
    })

    it('まだ出ていないときは何も並ばない', () => {
        const wrapper = mount(BingoHistory, { props: { history: [], maxNumber: 30 } })
        expect(wrapper.findAll('.history-item')).toHaveLength(0)
        expect(wrapper.find('.count').text()).toBe('0 / 30')
    })
})
