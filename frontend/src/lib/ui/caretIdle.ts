// The text caret stops blinking after a while without keyboard or mouse
// activity, and blinks again at the next one (see commands/caret.rs for why
// it matters on Linux). The same rest the terminal's cursor takes.

import { setCaretBlink } from '$lib/bridge/commands'
import { BlinkIdle } from '$lib/terminal/blinkIdle'

const EVENTS = ['keydown', 'pointerdown', 'focusin'] as const

/** Start watching for activity; returns the function that stops it. */
export function startCaretIdle(): () => void {
  const idle = new BlinkIdle(
    (blink) => void setCaretBlink(blink).catch(() => {}),
    () => true,
  )
  const wake = () => idle.activity()
  for (const e of EVENTS) window.addEventListener(e, wake, true)
  idle.activity()
  return () => {
    for (const e of EVENTS) window.removeEventListener(e, wake, true)
    idle.dispose()
    // Leave the caret as the system has it.
    void setCaretBlink(true).catch(() => {})
  }
}
