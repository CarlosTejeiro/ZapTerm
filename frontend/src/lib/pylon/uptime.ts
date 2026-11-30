// How long a session has been connected, as the status bar shows it.
//
// The text changes once a second only during the first minute, then once a
// minute. Every change of what is on screen makes WebKitGTK compose the whole
// window again, so a clock ticking every second kept the web process busy for
// as long as a session stayed connected, with nobody touching anything.

/** `0:07` during the first minute, then `5 min`, `1 h 05 min`. */
export function uptimeText(secs: number): string {
  const s = Math.max(0, Math.floor(secs))
  if (s < 60) return `0:${String(s).padStart(2, '0')}`
  const mins = Math.floor(s / 60)
  if (mins < 60) return `${mins} min`
  return `${Math.floor(mins / 60)} h ${String(mins % 60).padStart(2, '0')} min`
}

/** Milliseconds from `elapsedMs` until the text changes next. */
export function nextUptimeChange(elapsedMs: number): number {
  const e = Math.max(0, elapsedMs)
  const step = e < 60_000 ? 1000 : 60_000
  return step - (e % step)
}
