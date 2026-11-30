import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest'
import { BLINK_IDLE_MS, BlinkIdle } from './blinkIdle'

describe('BlinkIdle', () => {
  let calls: boolean[]
  let wanted: boolean
  let idle: BlinkIdle

  beforeEach(() => {
    vi.useFakeTimers()
    calls = []
    wanted = true
    idle = new BlinkIdle(
      (b) => calls.push(b),
      () => wanted,
    )
  })
  afterEach(() => {
    idle.dispose()
    vi.useRealTimers()
  })

  it('stops the blinking after the idle time', () => {
    idle.activity()
    vi.advanceTimersByTime(BLINK_IDLE_MS - 1)
    expect(calls).toEqual([])
    vi.advanceTimersByTime(1)
    expect(calls).toEqual([false])
  })

  it('activity puts the moment off, counted from the last activity', () => {
    idle.activity()
    vi.advanceTimersByTime(6000)
    idle.activity()
    vi.advanceTimersByTime(BLINK_IDLE_MS - 1)
    expect(calls).toEqual([])
    vi.advanceTimersByTime(1)
    expect(calls).toEqual([false])
  })

  it('blinks again at the next activity, and rests again later', () => {
    idle.activity()
    vi.advanceTimersByTime(BLINK_IDLE_MS)
    idle.activity()
    expect(calls).toEqual([false, true])
    vi.advanceTimersByTime(BLINK_IDLE_MS)
    expect(calls).toEqual([false, true, false])
  })

  it('a burst of output sets one timer, not one per chunk', () => {
    const set = vi.spyOn(globalThis, 'setTimeout')
    for (let i = 0; i < 500; i++) idle.activity()
    expect(set).toHaveBeenCalledTimes(1)
    set.mockRestore()
  })

  it('does nothing while the setting is off', () => {
    wanted = false
    idle.activity()
    vi.advanceTimersByTime(BLINK_IDLE_MS * 3)
    expect(calls).toEqual([])
  })

  it('follows the setting when it changes', () => {
    idle.activity()
    vi.advanceTimersByTime(BLINK_IDLE_MS)
    expect(calls).toEqual([false])
    // Turned off while resting: stays off, and activity no longer wakes it.
    wanted = false
    idle.sync()
    idle.activity()
    vi.advanceTimersByTime(BLINK_IDLE_MS * 2)
    expect(calls).toEqual([false, false])
    // Turned on again: blinks, then rests after the idle time.
    wanted = true
    idle.sync()
    expect(calls).toEqual([false, false, true])
    vi.advanceTimersByTime(BLINK_IDLE_MS)
    expect(calls).toEqual([false, false, true, false])
  })

  it('nothing fires after dispose', () => {
    idle.activity()
    idle.dispose()
    vi.advanceTimersByTime(BLINK_IDLE_MS * 2)
    expect(calls).toEqual([])
  })
})
