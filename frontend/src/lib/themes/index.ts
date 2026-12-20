export interface PylonTheme {
  name: string

  // Fonts
  fontUi: string
  fontMono: string

  // Chrome layout
  appBg: string
  bodyBg: string
  sidebarBg: string
  titlebarBg: string
  statusbarBg: string
  tabBarBg: string

  // Tabs
  tabActiveBg: string

  // Interactive
  accent: string
  accent2: string
  /** Foreground for text/icons sitting on top of an `accent`-filled surface
   *  (e.g. primary buttons). Dark on light accents, light on dark accents. */
  onAccent: string
  itemHoverBg: string
  itemActiveBg: string
  itemActiveBorder: string

  // Text
  textPrimary: string
  textMuted: string
  textDim: string

  // Borders
  border: string
  /** Corner radius of cards, lists and menus. Controls (buttons, inputs)
   *  use 4px less, dialogs and the terminal card 4px more. */
  radius: string

  // Status / connection
  ok: string
  warn: string
  err: string

  // Terminal
  terminal: {
    bg: string
    fg: string
    cursor: string
    dim: string
    ok: string
    warn: string
    err: string
    // ANSI
    black: string
    red: string
    green: string
    yellow: string
    blue: string
    magenta: string
    cyan: string
    white: string
    brightBlack: string
    brightRed: string
    brightGreen: string
    brightYellow: string
    brightBlue: string
    brightMagenta: string
    brightCyan: string
    brightWhite: string
  }

  // Effects
  glows: boolean
  windowShadow: string
}

/* ---------------------------------------------------------------------------
 * The 7 bundled themes: two light (Parchment, Porcelain) and five dark
 * (Midnight, the default, then Obsidian, Graphite, Copper and Dusk). The dark
 * ones keep their surfaces close to neutral and carry their character in one
 * accent colour: blue, violet, mint, amber and rose.
 * Except for Parchment, which
 * keeps its soft, low-contrast chrome, they use three clearly separated
 * surface levels — appBg/bodyBg (content), tabBarBg (one step towards the
 * sidebar), sidebarBg/titlebarBg/statusbarBg (frame) — and tabActiveBg is
 * the surface that stands out most from the tab bar. Tabs are
 * tinted with each session's own colour on top of these (see TabBar).
 * `itemActiveBg` is always accent at 10%; the active row is marked by
 * background + type weight (no border-left). Terminal palettes: black =
 * terminal bg lightened one step, brightBlack = dim, bright* = the base colour
 * at +10–15% lightness with the hue kept. ok/warn/err stay semantic (red
 * errors stay red in every theme).
 * ------------------------------------------------------------------------- */

// Bundled via @fontsource-variable (imported in main.ts); the plain names
// stay as fallbacks for environments where the webfonts fail to load.
const fontUi = '"Geist Variable", "Geist", "SF Pro Text", system-ui, sans-serif'
const fontMono = '"JetBrains Mono Variable", "JetBrains Mono", "Fira Code", ui-monospace, monospace'

/** Accent at 10% over transparent — shared recipe for the active-item fill. */
const activeMix = (accent: string) => `color-mix(in srgb, ${accent} 10%, transparent)`

// ── 1 · Parchment — warm light, soft ────────────────────────────────────────
export const parchment: PylonTheme = {
  name: 'parchment',
  fontUi,
  fontMono,

  appBg: '#f7f4ed',
  bodyBg: '#f7f4ed',
  sidebarBg: '#efebdf',
  titlebarBg: '#efebdf',
  statusbarBg: '#efebdf',
  tabBarBg: '#f7f4ed',

  tabActiveBg: '#efebdf',

  accent: '#564ca0',
  accent2: '#b3793a',
  onAccent: '#faf8f3',
  itemHoverBg: 'rgba(82,68,40,0.06)',
  itemActiveBg: activeMix('#564ca0'),
  itemActiveBorder: '#564ca0',

  textPrimary: '#2c2924',
  textMuted: '#6c6354',
  textDim: '#887d69',

  border: 'rgba(82,68,40,0.16)',
  radius: '10px',

  ok: '#3b885b',
  warn: '#a77924',
  err: '#b13a3a',

  terminal: {
    bg: '#20212b',
    fg: '#d6d8e0',
    cursor: '#9a91e8',
    dim: '#70748e',
    ok: '#5fb784',
    warn: '#d8a85e',
    err: '#e07474',
    black: '#2a2b37',
    red: '#e07474',
    green: '#5fb784',
    yellow: '#d8a85e',
    blue: '#5b8fc9',
    magenta: '#9a91e8',
    cyan: '#6fbdbc',
    white: '#eceef4',
    brightBlack: '#70748e',
    brightRed: '#e98c8c',
    brightGreen: '#74c697',
    brightYellow: '#e2b878',
    brightBlue: '#74a3d8',
    brightMagenta: '#b1aaf0',
    brightCyan: '#8acfce',
    brightWhite: '#ffffff',
  },

  glows: false,
  windowShadow: '0 24px 70px rgba(0,0,0,.15)',
}

// ── 2 · Porcelain — cool light, crisp blue accent ──────────────────────────
export const porcelain: PylonTheme = {
  name: 'porcelain',
  fontUi,
  fontMono,

  appBg: '#f3f6fa',
  bodyBg: '#f3f6fa',
  sidebarBg: '#e2e8f1',
  titlebarBg: '#dde4ee',
  statusbarBg: '#dde4ee',
  tabBarBg: '#ebeff5',

  tabActiveBg: '#fbfcfe',

  accent: '#2563d9',
  accent2: '#d4602f',
  onAccent: '#f7f9fb',
  itemHoverBg: 'rgba(40,60,90,0.07)',
  itemActiveBg: activeMix('#2563d9'),
  itemActiveBorder: '#2563d9',

  textPrimary: '#1b2028',
  textMuted: '#4a5563',
  textDim: '#677282',

  border: 'rgba(40,60,90,0.22)',
  radius: '10px',

  ok: '#23885a',
  warn: '#b5770f',
  err: '#c43a3a',

  terminal: {
    bg: '#1f242e',
    fg: '#d6dce4',
    cursor: '#8aa6e8',
    dim: '#6c7891',
    ok: '#5fb784',
    warn: '#d8a85e',
    err: '#e07474',
    black: '#29303c',
    red: '#e07474',
    green: '#5fb784',
    yellow: '#d8a85e',
    blue: '#82a8d8',
    magenta: '#b094cf',
    cyan: '#6fbdbc',
    white: '#eef1f6',
    brightBlack: '#6c7891',
    brightRed: '#e98c8c',
    brightGreen: '#74c697',
    brightYellow: '#e2b878',
    brightBlue: '#9abce4',
    brightMagenta: '#c2a8dd',
    brightCyan: '#8acfce',
    brightWhite: '#ffffff',
  },

  glows: false,
  windowShadow: '0 24px 70px rgba(0,0,0,.15)',
}

// ── 3 · Midnight — high-contrast dark, electric blue ───────────────────────
export const midnight: PylonTheme = {
  name: 'midnight',
  fontUi,
  fontMono,

  appBg: '#0b0f15',
  bodyBg: '#0b0f15',
  sidebarBg: '#131a23',
  titlebarBg: '#131a23',
  statusbarBg: '#131a23',
  tabBarBg: '#0f141c',

  tabActiveBg: '#1b2430',

  accent: '#4aa3ff',
  accent2: '#ffb347',
  onAccent: '#06111f',
  itemHoverBg: 'rgba(190,215,255,0.07)',
  itemActiveBg: activeMix('#4aa3ff'),
  itemActiveBorder: '#4aa3ff',

  textPrimary: '#f2f5f9',
  textMuted: '#a9b5c3',
  textDim: '#7b8796',

  border: 'rgba(190,215,255,0.18)',
  radius: '10px',

  ok: '#5fb784',
  warn: '#d8b16a',
  err: '#e07474',

  terminal: {
    bg: '#080b10',
    fg: '#d3dce6',
    cursor: '#8ab8e8',
    dim: '#5c6d81',
    ok: '#66bb8a',
    warn: '#d8b16a',
    err: '#e07474',
    black: '#1a1f27',
    red: '#e07474',
    green: '#66bb8a',
    yellow: '#d8b16a',
    blue: '#829cd8',
    magenta: '#b094cf',
    cyan: '#6fd8d8',
    white: '#eef3f8',
    brightBlack: '#5c6d81',
    brightRed: '#e98c8c',
    brightGreen: '#7ecca0',
    brightYellow: '#e2c184',
    brightBlue: '#9ab0e4',
    brightMagenta: '#c2a8dd',
    brightCyan: '#88e4e4',
    brightWhite: '#ffffff',
  },

  glows: false,
  windowShadow: '0 24px 70px rgba(0,0,0,.5)',
}

// ── 4 · Obsidian — near black, violet accent (darker than Midnight) ────────
export const obsidian: PylonTheme = {
  name: 'obsidian',
  fontUi,
  fontMono,

  appBg: '#050609',
  bodyBg: '#050609',
  sidebarBg: '#0d0f14',
  titlebarBg: '#0d0f14',
  statusbarBg: '#0d0f14',
  tabBarBg: '#090a0e',

  tabActiveBg: '#171a22',

  accent: '#9d8cff',
  accent2: '#f2a65a',
  onAccent: '#0e0a24',
  itemHoverBg: 'rgba(205,210,255,0.06)',
  itemActiveBg: activeMix('#9d8cff'),
  itemActiveBorder: '#9d8cff',

  textPrimary: '#eef0f6',
  textMuted: '#a0a6b6',
  textDim: '#727888',

  border: 'rgba(205,210,255,0.14)',
  radius: '10px',

  ok: '#5fb784',
  warn: '#d8b16a',
  err: '#e07474',

  terminal: {
    bg: '#000000',
    fg: '#d5d9e3',
    cursor: '#b3a7f7',
    dim: '#5b6173',
    ok: '#66bb8a',
    warn: '#d8b16a',
    err: '#e07474',
    black: '#14161c',
    red: '#e07474',
    green: '#66bb8a',
    yellow: '#d8b16a',
    blue: '#7f9ee0',
    magenta: '#b59cf0',
    cyan: '#6fd0d8',
    white: '#eceff5',
    brightBlack: '#5b6173',
    brightRed: '#e98c8c',
    brightGreen: '#7ecca0',
    brightYellow: '#e2c184',
    brightBlue: '#99b3ea',
    brightMagenta: '#c8b4f5',
    brightCyan: '#8adde3',
    brightWhite: '#ffffff',
  },

  glows: false,
  windowShadow: '0 24px 70px rgba(0,0,0,.6)',
}

// ── 5 · Graphite — neutral slate grey, mint accent (softer than Midnight) ──
export const graphite: PylonTheme = {
  name: 'graphite',
  fontUi,
  fontMono,

  appBg: '#1a1d22',
  bodyBg: '#1a1d22',
  sidebarBg: '#23272e',
  titlebarBg: '#23272e',
  statusbarBg: '#23272e',
  tabBarBg: '#1e2127',

  tabActiveBg: '#2e333c',

  accent: '#4fd1b5',
  accent2: '#ff9a76',
  onAccent: '#06201a',
  itemHoverBg: 'rgba(215,225,240,0.07)',
  itemActiveBg: activeMix('#4fd1b5'),
  itemActiveBorder: '#4fd1b5',

  textPrimary: '#eceff3',
  textMuted: '#aab2be',
  textDim: '#7e8794',

  border: 'rgba(215,225,240,0.16)',
  radius: '10px',

  ok: '#63bd8a',
  warn: '#d8b16a',
  err: '#e27a7a',

  terminal: {
    bg: '#14161a',
    fg: '#d4d9e0',
    cursor: '#7fdcc6',
    dim: '#667080',
    ok: '#63bd8a',
    warn: '#d8b16a',
    err: '#e27a7a',
    black: '#22252b',
    red: '#e27a7a',
    green: '#63bd8a',
    yellow: '#d8b16a',
    blue: '#7fa6d8',
    magenta: '#b89ad6',
    cyan: '#69cfc4',
    white: '#eceff3',
    brightBlack: '#667080',
    brightRed: '#ea9292',
    brightGreen: '#7ccd9f',
    brightYellow: '#e2c184',
    brightBlue: '#98b9e3',
    brightMagenta: '#c9afe2',
    brightCyan: '#85dcd2',
    brightWhite: '#ffffff',
  },

  glows: false,
  windowShadow: '0 24px 70px rgba(0,0,0,.45)',
}

// ── 6 · Copper — warm charcoal, amber accent ───────────────────────────────
export const copper: PylonTheme = {
  name: 'copper',
  fontUi,
  fontMono,

  appBg: '#141210',
  bodyBg: '#141210',
  sidebarBg: '#1e1b18',
  titlebarBg: '#1e1b18',
  statusbarBg: '#1e1b18',
  tabBarBg: '#181614',

  tabActiveBg: '#2a2622',

  accent: '#f0a04b',
  accent2: '#6fc3d0',
  onAccent: '#241405',
  itemHoverBg: 'rgba(255,228,200,0.07)',
  itemActiveBg: activeMix('#f0a04b'),
  itemActiveBorder: '#f0a04b',

  textPrimary: '#f3eee8',
  textMuted: '#b9ad9f',
  textDim: '#887d71',

  border: 'rgba(255,228,200,0.16)',
  radius: '10px',

  ok: '#6fbf8d',
  warn: '#d8b16a',
  err: '#e2776b',

  terminal: {
    bg: '#0e0c0a',
    fg: '#ddd6cc',
    cursor: '#f0b673',
    dim: '#6f665b',
    ok: '#7dbb82',
    warn: '#d8b15e',
    err: '#e2776b',
    black: '#1d1a16',
    red: '#e2776b',
    green: '#7dbb82',
    yellow: '#d8b15e',
    blue: '#7fa3c8',
    magenta: '#c493b0',
    cyan: '#7fc4c2',
    white: '#f1ebe1',
    brightBlack: '#6f665b',
    brightRed: '#ea8f85',
    brightGreen: '#93cc97',
    brightYellow: '#e2c178',
    brightBlue: '#98b7d6',
    brightMagenta: '#d3a9c2',
    brightCyan: '#97d3d1',
    brightWhite: '#fbf7ee',
  },

  glows: false,
  windowShadow: '0 24px 70px rgba(0,0,0,.5)',
}

// ── 7 · Dusk — plum grey, rose accent ──────────────────────────────────────
export const dusk: PylonTheme = {
  name: 'dusk',
  fontUi,
  fontMono,

  appBg: '#15131a',
  bodyBg: '#15131a',
  sidebarBg: '#1f1c26',
  titlebarBg: '#1f1c26',
  statusbarBg: '#1f1c26',
  tabBarBg: '#191720',

  tabActiveBg: '#2b2735',

  accent: '#ef8fb8',
  accent2: '#e8c170',
  onAccent: '#2c0d1c',
  itemHoverBg: 'rgba(232,218,255,0.07)',
  itemActiveBg: activeMix('#ef8fb8'),
  itemActiveBorder: '#ef8fb8',

  textPrimary: '#f1eef6',
  textMuted: '#b4adc3',
  textDim: '#847d95',

  border: 'rgba(232,218,255,0.16)',
  radius: '10px',

  ok: '#6fbf8d',
  warn: '#d8b16a',
  err: '#e56b6b',

  terminal: {
    bg: '#0f0d13',
    fg: '#dad6e2',
    cursor: '#f2a8c8',
    dim: '#696279',
    ok: '#6fbf8d',
    warn: '#d8b16a',
    err: '#e56b6b',
    black: '#1c1923',
    red: '#e56b6b',
    green: '#6fbf8d',
    yellow: '#d8b16a',
    blue: '#8a9de8',
    magenta: '#d79be0',
    cyan: '#7fd0ce',
    white: '#f0edf6',
    brightBlack: '#696279',
    brightRed: '#ec8787',
    brightGreen: '#86cda1',
    brightYellow: '#e2c184',
    brightBlue: '#a2b2ef',
    brightMagenta: '#e2b2e9',
    brightCyan: '#96dcda',
    brightWhite: '#ffffff',
  },

  glows: false,
  windowShadow: '0 24px 70px rgba(0,0,0,.5)',
}

export const themes: Record<string, PylonTheme> = {
  midnight,
  obsidian,
  graphite,
  copper,
  dusk,
  parchment,
  porcelain,
}

/** The theme of an install that has not chosen one. */
export const defaultTheme: PylonTheme = midnight

/** Themes that were renamed or removed → the one closest to them, so a saved
 *  choice keeps a similar look instead of falling back to the default.
 *  0.29.0 renamed Fjord, Nocturne and Oxide; 1.9.7 replaced Aurora with Dusk
 *  and Ember with Copper. */
export const themeAliases: Record<string, string> = {
  fjord: 'midnight',
  nocturne: 'dusk',
  oxide: 'copper',
  aurora: 'dusk',
  ember: 'copper',
}

/** Display labels for menus / palette / about, keyed like `themes`. */
export const themeLabels: Record<string, string> = {
  midnight: 'Midnight',
  obsidian: 'Obsidian',
  graphite: 'Graphite',
  copper: 'Copper',
  dusk: 'Dusk',
  parchment: 'Parchment',
  porcelain: 'Porcelain',
}

/** 'dark' or 'light' for a `#rrggbb` background, by its relative luminance
 *  (WCAG). Sets the root `color-scheme`, which native controls follow: without
 *  it a dark theme gets light-mode `<select>` popups that can render blank. */
export function colorSchemeFor(bg: string): 'dark' | 'light' {
  const m = /^#([0-9a-f]{2})([0-9a-f]{2})([0-9a-f]{2})$/i.exec(bg.trim())
  if (!m) return 'light'
  const lin = (h: string) => {
    const c = parseInt(h, 16) / 255
    return c <= 0.04045 ? c / 12.92 : ((c + 0.055) / 1.055) ** 2.4
  }
  const l = 0.2126 * lin(m[1]!) + 0.7152 * lin(m[2]!) + 0.0722 * lin(m[3]!)
  return l < 0.18 ? 'dark' : 'light'
}
