import { describe, expect, it } from 'vitest'
import { colorSchemeFor, defaultTheme, themeAliases, themeLabels, themes } from './index'

/** Relative luminance (WCAG) of a `#rrggbb` colour. */
function luminance(hex: string): number {
  const lin = (i: number) => {
    const c = parseInt(hex.slice(i, i + 2), 16) / 255
    return c <= 0.04045 ? c / 12.92 : ((c + 0.055) / 1.055) ** 2.4
  }
  return 0.2126 * lin(1) + 0.7152 * lin(3) + 0.0722 * lin(5)
}

/** Contrast ratio (WCAG) between two `#rrggbb` colours. */
function contrast(a: string, b: string): number {
  const [hi, lo] = [luminance(a), luminance(b)].sort((x, y) => y - x) as [number, number]
  return (hi + 0.05) / (lo + 0.05)
}

describe('bundled themes', () => {
  const all = Object.entries(themes)

  it('are registered under their own name, each with a label', () => {
    for (const [key, t] of all) {
      expect(t.name).toBe(key)
      expect(themeLabels[key]).toBeTruthy()
    }
    expect(Object.keys(themeLabels).sort()).toEqual(Object.keys(themes).sort())
  })

  it('open with Midnight, the default, and list the dark ones first', () => {
    expect(defaultTheme.name).toBe('midnight')
    expect(Object.keys(themes)).toEqual([
      'midnight',
      'obsidian',
      'graphite',
      'copper',
      'dusk',
      'parchment',
      'porcelain',
    ])
    expect(Object.keys(themeLabels)).toEqual(Object.keys(themes))
  })

  it('send every renamed or removed theme to one that exists', () => {
    for (const [old, now] of Object.entries(themeAliases)) {
      expect(themes[old], old).toBeUndefined()
      expect(themes[now], `${old} → ${now}`).toBeDefined()
    }
  })

  it('follow the shared recipes', () => {
    for (const [key, t] of all) {
      expect(t.itemActiveBg, key).toContain(t.accent)
      expect(t.itemActiveBorder, key).toBe(t.accent)
      expect(t.terminal.brightBlack, key).toBe(t.terminal.dim)
    }
  })

  it('keep text readable on their surfaces', () => {
    for (const [key, t] of all) {
      for (const surface of [t.appBg, t.sidebarBg, t.tabBarBg, t.tabActiveBg]) {
        expect(contrast(t.textPrimary, surface), `${key} primary on ${surface}`).toBeGreaterThan(7)
        expect(contrast(t.textMuted, surface), `${key} muted on ${surface}`).toBeGreaterThan(4.5)
      }
      expect(contrast(t.terminal.fg, t.terminal.bg), `${key} terminal`).toBeGreaterThan(7)
      expect(contrast(t.onAccent, t.accent), `${key} on accent`).toBeGreaterThan(4.5)
    }
  })

  it('keep the dark ones in order of darkness: Obsidian, Midnight, Graphite', () => {
    const l = (name: string) => luminance(themes[name]!.appBg)
    expect(l('obsidian')).toBeLessThan(l('midnight'))
    expect(l('midnight')).toBeLessThan(l('graphite'))
    for (const name of ['midnight', 'obsidian', 'graphite', 'copper', 'dusk'])
      expect(colorSchemeFor(themes[name]!.appBg), name).toBe('dark')
  })
})
