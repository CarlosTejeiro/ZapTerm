import { describe, expect, it } from 'vitest'
import { tabsToClose } from './tabClose'

describe('tabsToClose', () => {
  const ids = [1, 2, 3, 4]

  it('closes every other tab', () => {
    expect(tabsToClose(ids, 2, 'others')).toEqual([1, 3, 4])
  })

  it('closes the tabs to the right only', () => {
    expect(tabsToClose(ids, 2, 'right')).toEqual([3, 4])
    expect(tabsToClose(ids, 4, 'right')).toEqual([])
  })

  it('closes nothing for a tab that is not in the bar', () => {
    expect(tabsToClose(ids, 9, 'others')).toEqual([])
    expect(tabsToClose(ids, 9, 'right')).toEqual([])
  })
})
