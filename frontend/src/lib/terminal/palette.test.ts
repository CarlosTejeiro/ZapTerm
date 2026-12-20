import { describe, expect, it } from 'vitest'
import type { ColorScheme } from '$lib/bridge/types'
import { midnight } from '$lib/themes/index'
import {
  SCHEME_MIN_CONTRAST,
  resolveTerminalColours,
  sessionSchemeName,
  themePalette,
} from './palette'

const solarizedLight: ColorScheme = {
  id: 1,
  name: 'Solarized Light',
  is_builtin: true,
  palette_json: JSON.stringify({
    background: '#fdf6e3',
    foreground: '#657b83',
    cursor: '#586e75',
    black: '#073642',
    red: '#dc322f',
    green: '#859900',
    yellow: '#b58900',
    blue: '#268bd2',
    magenta: '#d33682',
    cyan: '#2aa198',
    white: '#eee8d5',
    brightBlack: '#002b36',
    brightRed: '#cb4b16',
    brightGreen: '#586e75',
    brightYellow: '#657b83',
    brightBlue: '#839496',
    brightMagenta: '#6c71c4',
    brightCyan: '#93a1a1',
    brightWhite: '#fdf6e3',
  }),
}
const dracula: ColorScheme = {
  id: 2,
  name: 'Dracula',
  is_builtin: true,
  palette_json: JSON.stringify({ background: '#282a36', foreground: '#f8f8f2' }),
}
const broken: ColorScheme = { id: 3, name: 'Broken', is_builtin: false, palette_json: '{nope' }
const schemes = [solarizedLight, dracula, broken]
const t = midnight.terminal

describe('resolveTerminalColours', () => {
  it('follows the app theme when no scheme is chosen', () => {
    const c = resolveTerminalColours(t, [null, ''], schemes)
    expect(c.fromScheme).toBe(false)
    expect(c.palette).toEqual(themePalette(t))
    expect(c.bg).toBe(t.bg)
    expect(c.dim).toBe(t.dim)
    expect(c.minimumContrastRatio).toBe(1)
  })

  it('applies the scheme chosen in Settings, frame included', () => {
    const c = resolveTerminalColours(t, [null, 'Solarized Light'], schemes)
    expect(c.fromScheme).toBe(true)
    expect(c.palette.background).toBe('#fdf6e3')
    expect(c.palette.yellow).toBe('#b58900')
    expect(c.bg).toBe('#fdf6e3')
    expect(c.fg).toBe('#657b83')
    expect(c.dim).toBe('#002b36')
    expect(c.minimumContrastRatio).toBe(SCHEME_MIN_CONTRAST)
  })

  it("puts the session's own scheme before the one in Settings", () => {
    const c = resolveTerminalColours(t, ['Dracula', 'Solarized Light'], schemes)
    expect(c.bg).toBe('#282a36')
  })

  it('fills colours a scheme leaves out from the theme', () => {
    const c = resolveTerminalColours(t, ['Dracula'], schemes)
    expect(c.palette.foreground).toBe('#f8f8f2')
    expect(c.palette.red).toBe(t.red)
    expect(c.palette.cursor).toBe(t.cursor)
  })

  it('skips names that match no scheme or a broken one', () => {
    expect(resolveTerminalColours(t, ['Gone', 'Solarized Light'], schemes).bg).toBe('#fdf6e3')
    expect(resolveTerminalColours(t, ['Broken'], schemes).fromScheme).toBe(false)
    expect(resolveTerminalColours(t, ['Gone'], []).bg).toBe(t.bg)
  })
})

describe('sessionSchemeName', () => {
  it('reads color_scheme from the session options', () => {
    expect(sessionSchemeName('{"color_scheme":"Dracula"}')).toBe('Dracula')
    expect(sessionSchemeName('{"color_scheme":""}')).toBeNull()
    expect(sessionSchemeName('{"other":1}')).toBeNull()
    expect(sessionSchemeName('not json')).toBeNull()
    expect(sessionSchemeName(null)).toBeNull()
    expect(sessionSchemeName(undefined)).toBeNull()
  })
})
