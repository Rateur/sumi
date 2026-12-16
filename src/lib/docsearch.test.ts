import { describe, expect, it } from 'vitest'
import { isOpenShortcut, panelHeight, rowsFor, searchOptions, step } from './docsearch'

describe('searchOptions', () => {
  it("asks Pagefind for the excerpts Pagefind UI asks for with sections, keeping Starlight's config", () => {
    expect(searchOptions({ ranking: { termFrequency: 1 } }, '/')).toEqual({
      ranking: { termFrequency: 1 },
      baseUrl: '/',
      excerptLength: 12,
    })
  })
})

const sub = (title: string, url: string, n: number) => ({
  title,
  url,
  excerpt: 'x <mark>y</mark>',
  locations: Array<number>(n).fill(0),
})

describe('rowsFor', () => {
  it('gives the page row with its excerpt, then its sections', () => {
    const rows = rowsFor({
      url: '/docs/battery/',
      excerpt: 'page <mark>bat</mark>',
      meta: { title: 'Battery' },
      sub_results: [sub('Battery', '/docs/battery/', 9), sub('Peeks', '/docs/battery/#peeks', 2)],
    })
    expect(rows).toEqual([
      { title: 'Battery', section: '', url: '/docs/battery/', excerpt: 'page <mark>bat</mark>' },
      { title: 'Battery', section: 'Peeks', url: '/docs/battery/#peeks', excerpt: 'x <mark>y</mark>' },
    ])
  })

  it('keeps the 3 sections with the most matches, in page order, as Pagefind UI does', () => {
    const subs = [sub('A', '/p/#a', 1), sub('B', '/p/#b', 5), sub('C', '/p/#c', 3), sub('D', '/p/#d', 4)]
    const rows = rowsFor({ url: '/p/', excerpt: '', meta: { title: 'P' }, sub_results: subs })
    expect(rows.map((r) => r.section)).toEqual(['', 'B', 'C', 'D'])
    expect(rows[0].excerpt).toBe('')
  })

  it("merges Starlight's top-of-page section into the page's row, keeping the same sections", () => {
    const subs = [sub('Battery', '/docs/battery/#_top', 9), sub('Panel', '/docs/battery/#panel', 5), sub('Bar', '/docs/battery/#bar', 4)]
    const rows = rowsFor({ url: '/docs/battery/', excerpt: 'all', meta: { title: 'Battery' }, sub_results: subs })
    expect(rows).toEqual([
      { title: 'Battery', section: '', url: '/docs/battery/', excerpt: 'x <mark>y</mark>' },
      { title: 'Battery', section: 'Panel', url: '/docs/battery/#panel', excerpt: 'x <mark>y</mark>' },
      { title: 'Battery', section: 'Bar', url: '/docs/battery/#bar', excerpt: 'x <mark>y</mark>' },
    ])
  })

  it('keeps a title as plain text', () => {
    const [row] = rowsFor({ url: '/p/', excerpt: '', meta: { title: '<img src=x>' }, sub_results: [] })
    expect(row.title).toBe('<img src=x>')
  })
})

describe('step', () => {
  it('clamps without wrapping', () => {
    expect(step(0, -1, 4)).toBe(0)
    expect(step(3, 1, 4)).toBe(3)
    expect(step(1, 1, 4)).toBe(2)
  })
})

describe('isOpenShortcut', () => {
  const k = (o: Partial<Parameters<typeof isOpenShortcut>[0]>) => ({
    key: '',
    code: '',
    ctrlKey: false,
    metaKey: false,
    altKey: false,
    shiftKey: false,
    isComposing: false,
    ...o,
  })

  it('opens on Ctrl+K, Cmd+K and Win+Alt+S', () => {
    expect(isOpenShortcut(k({ key: 'k', ctrlKey: true }), true)).toBe(true)
    expect(isOpenShortcut(k({ key: 'k', metaKey: true }), false)).toBe(true)
    expect(isOpenShortcut(k({ key: 's', code: 'KeyS', metaKey: true, altKey: true }), false)).toBe(true)
  })

  it("leaves Ctrl+Shift+K to the browser: Edge duplicates the tab with it", () => {
    expect(isOpenShortcut(k({ key: 'K', ctrlKey: true, shiftKey: true }), false)).toBe(false)
  })

  it('opens on / only outside a field', () => {
    expect(isOpenShortcut(k({ key: '/' }), false)).toBe(true)
    expect(isOpenShortcut(k({ key: '/' }), true)).toBe(false)
  })

  it('ignores keys while an IME composes', () => {
    expect(isOpenShortcut(k({ key: 'k', ctrlKey: true, isComposing: true }), false)).toBe(false)
  })
})

describe('panelHeight', () => {
  it('is the bar alone with no rows, and stops growing at five', () => {
    expect(panelHeight(0)).toBe(44)
    expect(panelHeight(1)).toBe(44 + 56 + 6)
    expect(panelHeight(9)).toBe(44 + 5 * 56 + 6)
  })
})
