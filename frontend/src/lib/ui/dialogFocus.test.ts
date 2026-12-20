import { describe, expect, it } from 'vitest'
import { dialogFocus, type FocusEnv } from './dialogFocus'

// Minimal stand-ins for DOM elements: the unit tests run in Node.
class El {
  children: El[] = []
  isConnected = true
  constructor(
    public doc: { activeElement: El | null; body: El | null },
    public attrs: Record<string, string> = {},
  ) {}
  hasAttribute(n: string) {
    return n in this.attrs
  }
  contains(other: unknown): boolean {
    return other === this || this.children.some((c) => c.contains(other))
  }
  querySelector() {
    return this.children.find((c) => !('disabled' in c.attrs)) ?? null
  }
  focus() {
    this.doc.activeElement = this
  }
}

function setup(rootAttrs: Record<string, string> = { tabindex: '-1' }) {
  const doc: { activeElement: El | null; body: El | null } = { activeElement: null, body: null }
  const body = new El(doc)
  doc.body = body
  doc.activeElement = body
  const terminal = new El(doc)
  const root = new El(doc, rootAttrs)
  const field = new El(doc)
  root.children.push(field)
  const frames: (() => void)[] = []
  const env = {
    doc,
    nextFrame: (fn: () => void) => frames.push(fn),
  } as unknown as FocusEnv
  const run = () => frames.splice(0).forEach((f) => f())
  return { doc, body, terminal, root, field, env, run }
}

const mount = (root: El, env: FocusEnv) => dialogFocus(root as unknown as HTMLElement, env)

describe('dialogFocus', () => {
  it('moves the focus from the terminal into the dialog, and back on close', () => {
    const t = setup()
    t.terminal.focus()
    const action = mount(t.root, t.env)
    t.run()
    expect(t.doc.activeElement).toBe(t.root)
    action.destroy()
    expect(t.doc.activeElement).toBe(t.terminal)
  })

  it("leaves a dialog's own focused field alone", () => {
    const t = setup()
    t.terminal.focus()
    mount(t.root, t.env)
    t.field.focus() // autofocus / $effect inside the dialog
    t.run()
    expect(t.doc.activeElement).toBe(t.field)
  })

  it('focuses the first control when the root is not focusable', () => {
    const t = setup({})
    t.terminal.focus()
    mount(t.root, t.env)
    t.run()
    expect(t.doc.activeElement).toBe(t.field)
  })

  it('does not take the focus back from something that took it after', () => {
    const t = setup()
    t.terminal.focus()
    const action = mount(t.root, t.env)
    t.run()
    const newTab = new El(t.doc)
    newTab.focus()
    action.destroy()
    expect(t.doc.activeElement).toBe(newTab)
  })

  it('does nothing after an early close, and skips a removed element', () => {
    const t = setup()
    t.terminal.focus()
    const action = mount(t.root, t.env)
    t.terminal.isConnected = false
    t.doc.activeElement = t.body
    action.destroy()
    t.run()
    expect(t.doc.activeElement).toBe(t.body)
  })
})
