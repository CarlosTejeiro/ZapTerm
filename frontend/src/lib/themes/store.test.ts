import { describe, it, expect, vi, beforeAll } from 'vitest'

vi.mock('$lib/bridge/commands', () => ({ setSetting: vi.fn() }))

// Vitest has no Svelte compiler: give the runes a plain implementation.
type Store = typeof import('./store.svelte')
let store: Store
beforeAll(async () => {
  ;(globalThis as unknown as { $state: <T>(v: T) => T }).$state = (v) => v
  store = await import('./store.svelte')
})

describe('theme store', () => {
  it('starts on Midnight, the default', () => {
    expect(store.getTheme().name).toBe('midnight')
  })

  it('maps a renamed or removed theme to the one closest to it', () => {
    store.setTheme('fjord')
    expect(store.getTheme().name).toBe('midnight')
    for (const old of ['nocturne', 'aurora']) {
      store.setTheme('porcelain')
      store.setTheme(old)
      expect(store.getTheme().name, old).toBe('dusk')
    }
    for (const old of ['oxide', 'ember']) {
      store.setTheme('porcelain')
      store.setTheme(old)
      expect(store.getTheme().name, old).toBe('copper')
    }
  })

  it('keeps the current theme for an unknown name', () => {
    store.setTheme('porcelain')
    store.setTheme('no-such-theme')
    expect(store.getTheme().name).toBe('porcelain')
  })
})
