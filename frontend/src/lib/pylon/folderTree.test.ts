import { describe, expect, it } from 'vitest'
import type { Folder } from '$lib/bridge/types'
import { rootFolders, sessionsInFolderTree } from './folderTree'

const f = (id: number, parent_id: number | null): Folder =>
  ({ id, parent_id, name: `f${id}`, sort_order: 0 }) as Folder

describe('rootFolders', () => {
  it('keeps only top-level folders', () => {
    expect(rootFolders([f(1, null), f(2, 1), f(3, 2), f(4, null)]).map((x) => x.id)).toEqual([1, 4])
  })
  it('shows a folder whose parent is gone at the root', () => {
    expect(rootFolders([f(1, null), f(2, 99)]).map((x) => x.id)).toEqual([1, 2])
  })
  it('does not lose folders caught in a parent loop', () => {
    const ids = rootFolders([f(1, null), f(2, 3), f(3, 2)]).map((x) => x.id)
    expect(ids).toEqual([1, 2, 3])
  })
})

describe('sessionsInFolderTree', () => {
  const s = (id: number, folder_id: number | null) => ({ id, folder_id })
  const folders = [f(1, null), f(2, 1), f(3, 2), f(4, null)]
  const sessions = [s(10, 2), s(11, 1), s(12, 3), s(13, 4), s(14, null), s(15, 1)]

  it("lists a folder's sessions, then its subfolders' sessions", () => {
    expect(sessionsInFolderTree(1, folders, sessions).map((x) => x.id)).toEqual([11, 15, 10, 12])
  })
  it('lists only what is below a subfolder', () => {
    expect(sessionsInFolderTree(2, folders, sessions).map((x) => x.id)).toEqual([10, 12])
  })
  it('is empty for a folder with no sessions', () => {
    expect(sessionsInFolderTree(99, folders, sessions)).toEqual([])
  })
  it('stops at a parent loop', () => {
    const loop = [f(5, 6), f(6, 5)]
    expect(sessionsInFolderTree(5, loop, [s(20, 5), s(21, 6)]).map((x) => x.id)).toEqual([20, 21])
  })
})
