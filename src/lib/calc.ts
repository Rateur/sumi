import type { Lang } from './intent'

/**
 * The command bar's calculations and unit conversions, without the DOM: `12*7`, `15 % de 80`, `5 km en mi`. A line
 * is one only when all of it reads as one, so a timer, an app or a question never turns into a sum.
 */

const LOCALES: Record<Lang, string> = { fr: 'fr-FR', en: 'en-US' }
/** Between a number and its unit, so they never part at the end of a line. */
const NBSP = String.fromCharCode(0xa0)

/** A number as the chip shows it, grouped in the reader's way, to `digits` significant digits. */
export function shown(n: number, lang: Lang, digits = 12, grouped = true): string {
  const rounded = Number(n.toPrecision(digits)) || 0
  return new Intl.NumberFormat(LOCALES[lang], { maximumFractionDigits: 10, useGrouping: grouped }).format(rounded)
}

/**
 * The line as numbers and operators: `×`, `x` between numbers and `·` multiply, `÷` and `:` divide, `²` and `³` are
 * powers, `π` and `pi` are π, `√` and `sqrt` a root. A colon stays a colon, as in 14:30. A comma is the decimal point, except in English before exactly
 * three digits, and a space between groups of three digits is a thousands separator.
 */
function prepare(line: string, lang: Lang): string {
  let s = line
    .toLowerCase()
    .replace(/^=|=$/g, '')
    .replace(/[×✕·]/g, '*')
    .replace(/(?<=[\d)%π]\s*)x(?=\s*[\d(.π√])/g, '*')
    .replace(/÷/g, '/')
    .replace(/[−–]/g, '-')
    .replace(/²/g, '^2')
    .replace(/³/g, '^3')
    .replace(/\bpi\b/g, 'π')
    .replace(/\bsqrt\b/g, '√')
    .replace(/(\d)\s(?=\d{3}(?!\d))/g, '$1')
  s = lang === 'en' ? s.replace(/(\d),(?=\d{3}(?![\d,.]))/g, '$1') : s
  return s.replace(/(\d),(?=\d)/g, '$1.').trim()
}

type Token = { kind: 'num'; value: number; pi?: boolean } | { kind: 'op'; value: string }

function tokens(s: string): Token[] | undefined {
  const out: Token[] = []
  const re = /\s*(?:(\d+(?:\.\d+)?|\.\d+)|([-+*/^%()!√π]))/y
  let at = 0
  while (at < s.length) {
    re.lastIndex = at
    const m = re.exec(s)
    if (!m) return /^\s*$/.test(s.slice(at)) ? out : undefined
    out.push(m[1] ? { kind: 'num', value: parseFloat(m[1]) } : m[2] === 'π' ? { kind: 'num', value: Math.PI, pi: true } : { kind: 'op', value: m[2] })
    at = re.lastIndex
  }
  return out
}

/** A value, and whether it was written as a percentage, which `a + b %` reads as b % of a. */
type Read = { value: number; percent: boolean }

function parse(list: Token[]): number | undefined {
  let i = 0
  const peek = () => list[i]
  const isOp = (v: string) => peek()?.kind === 'op' && peek()!.value === v
  const isClose = (t?: Token) => t?.kind === 'op' && t.value === ')'
  const fail = (): never => {
    throw new Error('not a sum')
  }
  const factorial = (n: number) => {
    if (!Number.isInteger(n) || n < 0 || n > 170) fail()
    let f = 1
    for (let k = 2; k <= n; k++) f *= k
    return f
  }
  function primary(): Read {
    const t = list[i++]
    if (!t) return fail()
    if (t.kind === 'num') return { value: t.value, percent: false }
    if (t.value === '(') {
      const inner = expr()
      if (!isOp(')')) fail()
      i++
      return { value: inner, percent: false }
    }
    if (t.value === '√') {
      const under = postfix()
      if (under.value < 0) fail()
      return { value: Math.sqrt(under.value), percent: false }
    }
    return fail()
  }
  function postfix(): Read {
    let r = primary()
    while (isOp('%') || isOp('!')) {
      r = list[i++].value === '%' ? { value: r.value / 100, percent: true } : { value: factorial(r.value), percent: false }
    }
    return r
  }
  // A power binds tighter than a sign before it: -2^2 is -4. Its exponent may carry its own sign.
  function power(): Read {
    const base = postfix()
    if (!isOp('^')) return base
    i++
    return { value: base.value ** signed().value, percent: false }
  }
  function signed(): Read {
    if (isOp('-') || isOp('+')) {
      const minus = list[i++].value === '-'
      const r = signed()
      return { value: minus ? -r.value : r.value, percent: r.percent }
    }
    return power()
  }
  // Juxtaposition multiplies before a bracket or π: 2(3+4), 2π.
  function term(): Read {
    let r = signed()
    for (;;) {
      if (isOp('*') || isOp('/')) {
        const op = list[i++].value
        const next = signed()
        r = { value: op === '*' ? r.value * next.value : r.value / next.value, percent: false }
      } else if (isOp('(') || (peek()?.kind === 'num' && ((peek() as { pi?: boolean }).pi || isClose(list[i - 1])))) {
        r = { value: r.value * signed().value, percent: false }
      } else return r
    }
  }
  function expr(): number {
    let value = term().value
    while (isOp('+') || isOp('-')) {
      const plus = list[i++].value === '+'
      const next = term()
      const amount = next.percent ? value * next.value : next.value
      value = plus ? value + amount : value - amount
    }
    return value
  }
  try {
    const value = expr()
    return i === list.length && Number.isFinite(value) ? value : undefined
  } catch {
    return undefined
  }
}

/**
 * The value of a sum, or nothing when the line isn't one: it needs an operator, a percentage, a root or a factorial.
 * `15 % de 80` and `15% of 80` take a share of a number. With `bare`, a number alone counts too.
 */
export function evaluate(line: string, lang: Lang, bare = false): number | undefined {
  const share = /^(.+?)\s*%\s*(?:de|du|des|d['’]|of)\s*(.+)$/i.exec(line.trim())
  if (share) {
    const [part, whole] = [evaluate(share[1], lang, true), evaluate(share[2], lang, true)]
    return part === undefined || whole === undefined ? undefined : (part / 100) * whole
  }
  const s = prepare(line, lang)
  if (!/^[\d.\s+\-*/^%()!√π]+$/.test(s) || !/\d|π/.test(s)) return
  if (bare && /^-?\d+(?:\.\d+)?$/.test(s.replace(/\s/g, ''))) return Number(s.replace(/\s/g, ''))
  // A sign alone, as `-5` or `+33 6 12…`, is no sum; 2π is one.
  if (!/[*/^%!√]|[\d)π]\s*[-+]|[\d)]\s*π/.test(s)) return
  const list = tokens(s)
  return list && parse(list)
}

type Dim = 'length' | 'mass' | 'volume' | 'speed' | 'time' | 'data' | 'temperature' | 'area'
type Unit = { dim: Dim; factor: number; fr: string; en: string; names: string[] }

const u = (dim: Dim, factor: number, fr: string, en: string, names: string) => ({
  dim,
  factor,
  fr,
  en,
  names: names.split('|'),
})

/** Each unit, by its size in the dimension's base unit (m, kg, L, m/s, s, byte, m²), and the names read for it. */
const UNITS: Unit[] = [
  u('length', 1000, 'km', 'km', 'km|kilometre|kilometres|kilomètre|kilomètres|kilometer|kilometers'),
  u('length', 1, 'm', 'm', 'm|metre|metres|mètre|mètres|meter|meters'),
  u('length', 0.01, 'cm', 'cm', 'cm|centimetre|centimetres|centimètre|centimètres|centimeter|centimeters'),
  u('length', 0.001, 'mm', 'mm', 'mm|millimetre|millimetres|millimètre|millimètres|millimeter|millimeters'),
  u('length', 1609.344, 'mi', 'mi', 'mi|mile|miles'),
  u('length', 0.9144, 'yd', 'yd', 'yd|yard|yards'),
  u('length', 0.3048, 'ft', 'ft', 'ft|foot|feet|pied|pieds'),
  u('length', 0.0254, 'in', 'in', 'in|inch|inches|pouce|pouces|"'),
  u('length', 1852, 'mille marin', 'nmi', 'nmi|mille marin|milles marins|nautical mile|nautical miles'),
  u('mass', 1000, 't', 't', 't|tonne|tonnes'),
  u('mass', 1, 'kg', 'kg', 'kg|kilo|kilos|kilogramme|kilogrammes|kilogram|kilograms'),
  u('mass', 0.001, 'g', 'g', 'g|gramme|grammes|gram|grams'),
  u('mass', 1e-6, 'mg', 'mg', 'mg|milligramme|milligrammes|milligram|milligrams'),
  u('mass', 0.45359237, 'lb', 'lb', 'lb|lbs|livre|livres|pound|pounds'),
  u('mass', 0.028349523125, 'oz', 'oz', 'oz|once|onces|ounce|ounces'),
  u('mass', 6.35029318, 'st', 'st', 'st|stone|stones'),
  u('volume', 1, 'L', 'L', 'l|litre|litres|liter|liters'),
  u('volume', 0.1, 'dL', 'dL', 'dl|décilitre|décilitres|decilitre|decilitres|deciliter|deciliters'),
  u('volume', 0.01, 'cL', 'cL', 'cl|centilitre|centilitres|centiliter|centiliters'),
  u('volume', 0.001, 'mL', 'mL', 'ml|millilitre|millilitres|milliliter|milliliters'),
  u('volume', 1000, 'm³', 'm³', 'm3|m³|mètre cube|mètres cubes|cubic meter|cubic meters'),
  u('volume', 3.785411784, 'gal', 'gal', 'gal|gallon|gallons'),
  u('volume', 0.2365882365, 'tasse', 'cup', 'cup|cups|tasse|tasses'),
  u('volume', 0.0295735295625, 'fl oz', 'fl oz', 'fl oz|floz'),
  u('speed', 1 / 3.6, 'km/h', 'km/h', 'km/h|kmh|kph'),
  u('speed', 0.44704, 'mph', 'mph', 'mph|mi/h'),
  u('speed', 1, 'm/s', 'm/s', 'm/s'),
  u('speed', 1852 / 3600, 'nd', 'kn', 'kn|kt|nd|noeud|noeuds|nœud|nœuds|knot|knots'),
  u('time', 0.001, 'ms', 'ms', 'ms|milliseconde|millisecondes|millisecond|milliseconds'),
  u('time', 1, 's', 's', 's|sec|seconde|secondes|second|seconds'),
  u('time', 60, 'min', 'min', 'min|mn|minute|minutes'),
  u('time', 3600, 'h', 'h', 'h|hr|hrs|heure|heures|hour|hours'),
  u('time', 86400, 'j', 'd', 'j|d|jour|jours|day|days'),
  u('time', 604800, 'sem', 'wk', 'sem|wk|semaine|semaines|week|weeks'),
  u('time', 31557600, 'an', 'yr', 'an|ans|année|années|yr|yrs|year|years'),
  u('data', 1, 'o', 'B', 'o|b|octet|octets|byte|bytes'),
  u('data', 1e3, 'Ko', 'KB', 'ko|kb|kilooctet|kilooctets|kilobyte|kilobytes'),
  u('data', 1e6, 'Mo', 'MB', 'mo|mb|mégaoctet|mégaoctets|megaoctet|megaoctets|megabyte|megabytes'),
  u('data', 1e9, 'Go', 'GB', 'go|gb|gigaoctet|gigaoctets|gigabyte|gigabytes'),
  u('data', 1e12, 'To', 'TB', 'to|tb|téraoctet|téraoctets|teraoctet|teraoctets|terabyte|terabytes'),
  u('data', 1024, 'Kio', 'KiB', 'kio|kib'),
  u('data', 1024 ** 2, 'Mio', 'MiB', 'mio|mib'),
  u('data', 1024 ** 3, 'Gio', 'GiB', 'gio|gib'),
  u('data', 1024 ** 4, 'Tio', 'TiB', 'tio|tib'),
  u('temperature', 0, '°C', '°C', '°c|c|celsius|degré celsius|degrés celsius|degree celsius|degrees celsius'),
  u('temperature', 0, '°F', '°F', '°f|f|fahrenheit|degré fahrenheit|degrés fahrenheit|degree fahrenheit|degrees fahrenheit'),
  u('temperature', 0, 'K', 'K', 'k|kelvin|kelvins'),
  u('area', 1, 'm²', 'm²', 'm2|m²|mètre carré|mètres carrés|square meter|square meters|sq m'),
  u('area', 1e6, 'km²', 'km²', 'km2|km²|kilomètre carré|kilomètres carrés|square kilometer|square kilometers|sq km'),
  u('area', 1e-4, 'cm²', 'cm²', 'cm2|cm²'),
  u('area', 1e4, 'ha', 'ha', 'ha|hectare|hectares'),
  u('area', 4046.8564224, 'acre', 'acre', 'acre|acres'),
  u('area', 0.09290304, 'ft²', 'ft²', 'ft2|ft²|sq ft|square foot|square feet'),
]

const BY_NAME = new Map(UNITS.flatMap((unit) => unit.names.map((name) => [name, unit] as const)))

const unitOf = (name: string) => BY_NAME.get(name.trim().replace(/\s+/g, ' ').replace(/\.$/, ''))

/** Temperatures in kelvins and back. */
const toKelvin = (v: number, unit: Unit) => (unit.fr === '°C' ? v + 273.15 : unit.fr === '°F' ? ((v - 32) * 5) / 9 + 273.15 : v)
const fromKelvin = (v: number, unit: Unit) => (unit.fr === '°C' ? v - 273.15 : unit.fr === '°F' ? ((v - 273.15) * 9) / 5 + 32 : v)

/** `5 km en mi`, `5km in mi`, `100 °F to °C`: the value in the second unit, of the same kind, or nothing. */
export function convert(line: string, lang: Lang): { value: number; unit: string } | undefined {
  const s = line.toLowerCase().replace(/\s+/g, ' ').trim()
  const m = /^(-?[\d\s.,]*\d)\s*(.+?)\s+(?:en|in|to|vers|into|=|->|→)\s+(.+)$/.exec(s)
  if (!m) return
  const number = Number(prepare(m[1], lang).replace(/\s/g, ''))
  const [from, to] = [unitOf(m[2]), unitOf(m[3])]
  if (!Number.isFinite(number) || !from || !to || from.dim !== to.dim) return
  const value =
    from.dim === 'temperature' ? fromKelvin(toKelvin(number, from), to) : (number * from.factor) / to.factor
  return { value, unit: to[lang] }
}

/**
 * The line's answer: what the chip shows after « = », and what Enter copies, without grouping so it pastes as a
 * number. Conversions keep five significant digits, sums twelve.
 */
export function calculate(line: string, lang: Lang): { shown: string; copied: string } | undefined {
  const conversion = convert(line, lang)
  if (conversion) {
    const value = (grouped: boolean) => shown(conversion.value, lang, 5, grouped)
    return { shown: `${value(true)}${NBSP}${conversion.unit}`, copied: `${value(false)} ${conversion.unit}` }
  }
  const value = evaluate(line, lang)
  if (value === undefined) return
  return { shown: shown(value, lang), copied: shown(value, lang, 12, false) }
}
