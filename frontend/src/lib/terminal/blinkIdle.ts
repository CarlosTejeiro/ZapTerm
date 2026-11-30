// The cursor stops blinking after a while without activity, and blinks again
// at the next key, output or focus. GTK rests its text caret the same way
// (its `gtk-cursor-blink-timeout` setting).
//
// Each blink changes what is on screen, and every such change makes WebKitGTK
// compose the whole window again. A cursor left blinking in an idle session
// kept the web process busy for as long as the window stayed open.

/** How long the cursor keeps blinking with nothing happening. */
export const BLINK_IDLE_MS = 10_000

export class BlinkIdle {
  private timer: ReturnType<typeof setTimeout> | null = null
  private lastAt = 0
  private resting = false

  /**
   * @param apply   turn the terminal's cursor blinking on or off
   * @param wanted  the user's "Cursor blink" setting
   */
  constructor(
    private readonly apply: (blink: boolean) => void,
    private readonly wanted: () => boolean,
    private readonly idleMs = BLINK_IDLE_MS,
  ) {}

  /** A key, output or focus: blink again (if the setting is on) and wait anew.
   *  Cheap enough to call for every chunk of output. */
  activity(): void {
    this.lastAt = Date.now()
    if (!this.wanted()) return
    if (this.resting) {
      this.resting = false
      this.apply(true)
    }
    if (this.timer === null) this.arm(this.idleMs)
  }

  /** The setting changed: apply it and start waiting again. */
  sync(): void {
    this.clear()
    this.resting = false
    this.apply(this.wanted())
    this.activity()
  }

  dispose(): void {
    this.clear()
  }

  private arm(ms: number): void {
    this.timer = setTimeout(() => this.fire(), ms)
  }

  private clear(): void {
    if (this.timer !== null) clearTimeout(this.timer)
    this.timer = null
  }

  private fire(): void {
    this.timer = null
    if (!this.wanted()) return
    // Activity since the wait began: wait out what is left of it.
    const left = this.idleMs - (Date.now() - this.lastAt)
    if (left > 0) {
      this.arm(left)
      return
    }
    this.resting = true
    this.apply(false)
  }
}
