// Writes the end of THIRD_PARTY_NOTICES.md, from "## Rust crates" on: the licence of every crate linked into Sumi.exe,
// from the crates' own files, MIT when a crate offers it. The rest of that file is written by hand.
import { execFileSync } from 'node:child_process'
import { readdirSync, readFileSync, writeFileSync } from 'node:fs'
import { dirname, join } from 'node:path'

const FILE = 'THIRD_PARTY_NOTICES.md'
const TITLE = '## Rust crates\n'
// Published without their licence's text: who has the same one, or whose section is written by hand.
const LIKE = { 'alloc-stdlib': 'alloc-no-stdlib' }
// Code under a licence of its own, in a folder of the crate.
const INSIDE = { 'regex-syntax': 'src/unicode_tables/LICENSE-UNICODE' }
const BY_HAND = ['sumi', 'webview2-com', 'webview2-com-sys']

const cargo = (...args) =>
  execFileSync('cargo', [...args, '--manifest-path', 'src-tauri/Cargo.toml', '--locked'], { encoding: 'utf8', maxBuffer: 1 << 28 })
const target = 'x86_64-pc-windows-msvc'
const linked = new Set(
  cargo('tree', '--target', target, '-e', 'normal,no-proc-macro', '--prefix', 'none', '--no-dedupe', '-f', '{p}')
    .trim()
    .split('\n')
    .map((line) => line.split(' ').slice(0, 2).join(' ')),
)
const crates = JSON.parse(cargo('metadata', '--format-version', '1', '--filter-platform', target))
  .packages.filter((p) => linked.has(`${p.name} v${p.version}`))
  .sort((a, b) => (a.name < b.name ? -1 : 1))
if (crates.length !== linked.size) throw new Error(`${crates.length} crates found of ${linked.size}`)

const read = (file) => readFileSync(file, 'utf8').replace(/^\uFEFF/, '').replaceAll('\r', '').trim()
/** The texts a crate is used under: its MIT one if it offers it, with the file that names the authors when that one
 * doesn't, or all it has. */
function texts({ name, manifest_path, license }) {
  const dir = dirname(manifest_path)
  const all = readdirSync(dir, { withFileTypes: true })
    .filter((f) => f.isFile() && /^(licen[cs]e|copying|copyright|notice|unlicense)/i.test(f.name))
    .map((f) => ({ name: f.name, text: read(join(dir, f.name)) }))
  const mit = !/ AND /.test(license) && /\bMIT\b/.test(license)
  const one = mit && (all.find((f) => /mit/i.test(f.name)) ?? all.find((f) => /permission is hereby granted, free of charge/i.test(f.text)))
  const nameless = one && !/copyright (\(c\)|©|\d)/i.test(one.text)
  const kept = one ? all.filter((f) => f === one || /^notice/i.test(f.name) || (nameless && !/apache/i.test(f.name))) : all
  return [...kept.map((f) => f.text), ...(INSIDE[name] ? [read(join(dir, INSIDE[name]))] : [])]
}

// Crates with the same text share it, whatever its line breaks.
const groups = new Map()
const add = (crate, text) => {
  const key = text.replace(/\s+/g, ' ')
  if (!groups.has(key)) groups.set(key, { text, crates: new Map() })
  groups.get(key).crates.set(crate.name, crate.repository)
}
for (const crate of crates.filter((c) => !BY_HAND.includes(c.name))) {
  const found = texts(crates.find((c) => c.name === LIKE[crate.name]) ?? crate)
  if (!found.length) throw new Error(`${crate.name} has no licence file: add its text to ${FILE} by hand`)
  found.forEach((text) => add(crate, text))
}

const link = ([name, url]) => (url ? `[${name}](${url})` : name)
const sections = [...groups.values()].map((g) => `${[...g.crates].map(link).join(', ')}\n\n\`\`\`\n${g.text}\n\`\`\`\n`)
const [byHand, before] = readFileSync(FILE, 'utf8').replaceAll('\r', '').split(TITLE)
if (before === undefined) throw new Error(`${FILE} has no "${TITLE.trim()}" title`)
writeFileSync(FILE, `${byHand}${TITLE}\nLinked into \`Sumi.exe\`, with the licence each is used under. Their source is at their links.\n\n${sections.join('\n')}`)
console.log(`${crates.length - 1} crates, ${groups.size} texts`)
