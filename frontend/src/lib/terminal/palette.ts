import type { ColorPalette, ColorScheme } from '$lib/bridge/types'
import type { PylonTheme } from '$lib/themes/index'

type ThemeTerminal = PylonTheme['terminal']

/** WCAG AA for normal text. Applied when a colour scheme replaces the theme's
 *  palette: schemes such as Solarized Light have ANSI colours (yellow, cyan)
 *  and highlight-rule colours that are hard to read on their background. The
 *  bundled themes are tuned for their own background (their dim grey sits
 *  just under 4.5 on purpose), so they keep xterm's default of 1. */
export const SCHEME_MIN_CONTRAST = 4.5

/** The colours a terminal pane is drawn with: the xterm palette plus the few
 *  the pane card around it uses (header, padding, overlays, badges). */
export interface TerminalColours {
  palette: ColorPalette
  bg: string
  fg: string
  dim: string
  cursor: string
  ok: string
  warn: string
  err: string
  /** True when a colour scheme replaces the app theme's palette. */
  fromScheme: boolean
  minimumContrastRatio: number
}

const PALETTE_KEYS: (keyof ColorPalette)[] = [
  'background',
  'foreground',
  'cursor',
  'black',
  'red',
  'green',
  'yellow',
  'blue',
  'magenta',
  'cyan',
  'white',
  'brightBlack',
  'brightRed',
  'brightGreen',
  'brightYellow',
  'brightBlue',
  'brightMagenta',
  'brightCyan',
  'brightWhite',
]

export function themePalette(t: ThemeTerminal): ColorPalette {
  return {
    background: t.bg,
    foreground: t.fg,
    cursor: t.cursor,
    black: t.black,
    red: t.red,
    green: t.green,
    yellow: t.yellow,
    blue: t.blue,
    magenta: t.magenta,
    cyan: t.cyan,
    white: t.white,
    brightBlack: t.brightBlack,
    brightRed: t.brightRed,
    brightGreen: t.brightGreen,
    brightYellow: t.brightYellow,
    brightBlue: t.brightBlue,
    brightMagenta: t.brightMagenta,
    brightCyan: t.brightCyan,
    brightWhite: t.brightWhite,
  }
}

/** The `color_scheme` a saved session sets in its options, if any. */
export function sessionSchemeName(optionsJson: string | null | undefined): string | null {
  if (!optionsJson) return null
  try {
    const opts = JSON.parse(optionsJson) as { color_scheme?: unknown }
    return typeof opts.color_scheme === 'string' && opts.color_scheme ? opts.color_scheme : null
  } catch {
    return null
  }
}

function schemePalette(scheme: ColorScheme, base: ColorPalette): ColorPalette | null {
  let parsed: unknown
  try {
    parsed = JSON.parse(scheme.palette_json)
  } catch {
    return null
  }
  if (!parsed || typeof parsed !== 'object') return null
  const src = parsed as Record<string, unknown>
  const out = { ...base }
  for (const k of PALETTE_KEYS) {
    const v = src[k]
    if (typeof v === 'string' && v.trim()) out[k] = v
  }
  return out
}

/**
 * Pick a terminal's colours: the session's own scheme, else the scheme chosen
 * in Settings, else the app theme's palette. A name that matches no scheme
 * (deleted, or from another device) is skipped; an empty name means "follow
 * the app theme".
 */
export function resolveTerminalColours(
  theme: ThemeTerminal,
  names: (string | null | undefined)[],
  schemes: ColorScheme[],
): TerminalColours {
  const base = themePalette(theme)
  for (const name of names) {
    if (!name) continue
    const scheme = schemes.find((s) => s.name === name)
    const palette = scheme ? schemePalette(scheme, base) : null
    if (!palette) continue
    return {
      palette,
      bg: palette.background,
      fg: palette.foreground,
      dim: palette.brightBlack,
      cursor: palette.cursor,
      ok: palette.green,
      warn: palette.yellow,
      err: palette.red,
      fromScheme: true,
      minimumContrastRatio: SCHEME_MIN_CONTRAST,
    }
  }
  return {
    palette: base,
    bg: theme.bg,
    fg: theme.fg,
    dim: theme.dim,
    cursor: theme.cursor,
    ok: theme.ok,
    warn: theme.warn,
    err: theme.err,
    fromScheme: false,
    minimumContrastRatio: 1,
  }
}
