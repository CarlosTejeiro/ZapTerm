// How long a session has been connected, as the status bar shows it.
//
// The text changes once a minute. Every change of what is on screen makes
// WebKitGTK compose the whole window again, so a clock ticking every second
// kept the web process busy for as long as a session stayed connected, with
// nobody touching anything.

/** `<1 min`, then `5 min`, `1 h 05 min`. */
export function uptimeText(secs: number): string {
  const mins = Math.floor(Math.max(0, secs) / 60)
  if (mins < 1) return '<1 min'
  if (mins < 60) return `${mins} min`
  return `${Math.floor(mins / 60)} h ${String(mins % 60).padStart(2, '0')} min`
}

/** Milliseconds from `elapsedMs` until the text changes next. */
export function nextUptimeChange(elapsedMs: number): number {
  return 60_000 - (Math.max(0, elapsedMs) % 60_000)
}
