// The docs' search: Pagefind's results as the rows of Sumi's list, and the keys that open it.
import { LIST } from './shapes'

export type PagefindSub = { title: string; url: string; excerpt: string; locations: number[] }
export type PagefindData = {
  url: string
  excerpt: string
  meta: { title: string; url?: string }
  sub_results: PagefindSub[]
}
/** A row: `section` is '' for the page itself, `excerpt` is Pagefind's HTML, with `<mark>` around the words found. */
export type Row = { title: string; section: string; url: string; excerpt: string }

/** Pagefind's options as its own UI sets them with sections: 12-word excerpts keep the words found in a short row. */
export const searchOptions = (config: object, baseUrl: string) => ({ ...config, baseUrl, excerptLength: 12 })

/** The page's row, then its sections, as Pagefind's own UI picks them (`result_with_subs.svelte`). */
export function rowsFor(data: PagefindData): Row[] {
  const url = data.meta.url || data.url
  const root = data.sub_results[0]?.url === url
  const subs = thin(root ? data.sub_results.slice(1) : data.sub_results, 3)
  // Starlight's pages open on a `#_top` section named as the page: it is the page's own row, not a second one.
  const top = !root && subs[0]?.url === `${url}#_top` ? subs.shift() : undefined
  return [
    { title: data.meta.title, section: '', url, excerpt: root ? data.excerpt : (top?.excerpt ?? '') },
    ...subs.map((s) => ({ title: data.meta.title, section: s.title, url: s.url, excerpt: s.excerpt })),
  ]
}

/** Past `limit`, the sections with the most matches, kept in page order. */
function thin(subs: PagefindSub[], limit: number): PagefindSub[] {
  if (subs.length <= limit) return subs
  const top = [...subs]
    .sort((a, b) => b.locations.length - a.locations.length)
    .slice(0, limit)
    .map((s) => s.url)
  return subs.filter((s) => top.includes(s.url))
}

/** The next selection, held at either end as the app's list is. */
export const step = (index: number, delta: 1 | -1, count: number) => Math.max(0, Math.min(count - 1, index + delta))

type Keys = Pick<KeyboardEvent, 'key' | 'code' | 'ctrlKey' | 'metaKey' | 'altKey' | 'shiftKey' | 'isComposing'>

/** Ctrl+K or Cmd+K, `/` outside a field, and Win+Alt+S, the app's own bar, shown nowhere. */
export function isOpenShortcut(e: Keys, inField: boolean): boolean {
  if (e.isComposing) return false
  if ((e.ctrlKey || e.metaKey) && !e.altKey && !e.shiftKey && e.key.toLowerCase() === 'k') return true
  if (e.metaKey && e.altKey && e.code === 'KeyS') return true
  return e.key === '/' && !inField && !e.ctrlKey && !e.metaKey && !e.altKey
}

/** The bar's row, then up to five rows of `rowH`, and the inset under them. */
export const panelHeight = (rows: number, rowH = 56) =>
  rows === 0 ? LIST.field : LIST.field + Math.min(rows, LIST.rows) * rowH + LIST.inset
