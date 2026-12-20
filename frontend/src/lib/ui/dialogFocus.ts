/**
 * Svelte action for a modal dialog's root (the overlay that listens for
 * Escape). Dialogs handle their keys on that element, so they only see them
 * while the focus is inside: opened from a button or a shortcut, the focus
 * stayed on that button or on the terminal, Escape never reached the dialog,
 * and with a terminal focused it (and everything typed) went to the shell
 * behind the dialog.
 *
 * On mount, once the dialog has had a frame to focus its own field
 * (autofocus, an $effect), the focus moves into the dialog if it is still
 * outside: onto the root when it is focusable (tabindex), else onto the
 * first focusable element inside. On destroy, the focus goes back to where it
 * was before, unless something else has taken it in the meantime.
 */

const FOCUSABLE =
  'button:not([disabled]), input:not([disabled]), select:not([disabled]), textarea:not([disabled]), a[href], [tabindex]:not([tabindex="-1"])'

export interface FocusEnv {
  doc: Pick<Document, 'activeElement' | 'body'>
  nextFrame: (fn: () => void) => void
}

const browserEnv = (): FocusEnv => ({
  doc: document,
  nextFrame: (fn) => requestAnimationFrame(() => fn()),
})

export function dialogFocus(node: HTMLElement, env: FocusEnv = browserEnv()) {
  const { doc } = env
  const before = doc.activeElement as HTMLElement | null
  let destroyed = false

  env.nextFrame(() => {
    if (destroyed || node.contains(doc.activeElement)) return
    const target = node.hasAttribute('tabindex') ? node : node.querySelector<HTMLElement>(FOCUSABLE)
    target?.focus({ preventScroll: true })
  })

  return {
    destroy() {
      destroyed = true
      const active = doc.activeElement
      const lost = !active || active === doc.body || node.contains(active)
      if (lost && before && before !== doc.body && before.isConnected) {
        before.focus({ preventScroll: true })
      }
    },
  }
}
