import type { Folder } from '$lib/bridge/types'

/**
 * Top-level folders of the sidebar tree. A folder is a root when it has no
 * parent or its parent no longer exists; folders caught in a parent loop
 * (never reachable from a root) are shown at the root too, so none is lost.
 */
export function rootFolders(folders: Folder[]): Folder[] {
  const ids = new Set(folders.map((f) => f.id))
  const roots = folders.filter((f) => f.parent_id == null || !ids.has(f.parent_id))
  const reached = new Set<number>()
  const visit = (id: number) => {
    if (reached.has(id)) return
    reached.add(id)
    for (const c of folders) if (c.parent_id === id) visit(c.id)
  }
  for (const r of roots) visit(r.id)
  return [...roots, ...folders.filter((f) => !reached.has(f.id))]
}

/**
 * The sessions of a folder and of all its subfolders, in sidebar order: the
 * folder's own sessions first, then each subfolder's, depth first. A folder
 * met twice (a parent loop) is only walked once.
 */
export function sessionsInFolderTree<S extends { folder_id: number | null }>(
  folderId: number,
  folders: Folder[],
  sessions: S[],
): S[] {
  const out: S[] = []
  const seen = new Set<number>()
  const walk = (id: number) => {
    if (seen.has(id)) return
    seen.add(id)
    for (const s of sessions) if (s.folder_id === id) out.push(s)
    for (const c of folders) if (c.parent_id === id && c.id !== id) walk(c.id)
  }
  walk(folderId)
  return out
}
