/**
 * Which tabs a "close several" action from a tab's right-click menu closes,
 * as VS Code does: every other tab, or every tab to the right of it.
 * `ids` are the tab ids in bar order; the clicked tab itself always stays.
 */
export type CloseScope = 'others' | 'right'

export function tabsToClose(ids: number[], clicked: number, scope: CloseScope): number[] {
  const at = ids.indexOf(clicked)
  if (at < 0) return []
  return scope === 'others' ? ids.filter((id) => id !== clicked) : ids.slice(at + 1)
}
