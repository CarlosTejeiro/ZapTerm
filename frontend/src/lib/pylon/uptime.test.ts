import { describe, expect, it } from 'vitest'
import { nextUptimeChange, uptimeText } from './uptime'

describe('uptimeText', () => {
  it('counts seconds during the first minute', () => {
    expect(uptimeText(0)).toBe('0:00')
    expect(uptimeText(7)).toBe('0:07')
    expect(uptimeText(59.9)).toBe('0:59')
  })
  it('then counts minutes', () => {
    expect(uptimeText(60)).toBe('1 min')
    expect(uptimeText(119)).toBe('1 min')
    expect(uptimeText(59 * 60 + 59)).toBe('59 min')
  })
  it('and hours with the minutes', () => {
    expect(uptimeText(3600)).toBe('1 h 00 min')
    expect(uptimeText(3600 + 5 * 60 + 30)).toBe('1 h 05 min')
    expect(uptimeText(26 * 3600 + 40 * 60)).toBe('26 h 40 min')
  })
  it('never goes below zero', () => {
    expect(uptimeText(-3)).toBe('0:00')
  })
})

describe('nextUptimeChange', () => {
  it('is the next second during the first minute', () => {
    expect(nextUptimeChange(0)).toBe(1000)
    expect(nextUptimeChange(1250)).toBe(750)
    expect(nextUptimeChange(59_990)).toBe(10)
  })
  it('is the next minute after that', () => {
    expect(nextUptimeChange(60_000)).toBe(60_000)
    expect(nextUptimeChange(61_000)).toBe(59_000)
    expect(nextUptimeChange(3_600_000 + 59_999)).toBe(1)
  })
  it('the text is different at each change and the same in between', () => {
    let t = 0
    for (let i = 0; i < 200; i++) {
      const wait = nextUptimeChange(t)
      expect(wait).toBeGreaterThan(0)
      expect(uptimeText((t + wait - 1) / 1000)).toBe(uptimeText(t / 1000))
      expect(uptimeText((t + wait) / 1000)).not.toBe(uptimeText(t / 1000))
      t += wait
    }
    expect(t).toBe(60_000 + 140 * 60_000)
  })
})
