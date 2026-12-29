/**
 * The settings, without the DOM: what the file holds (src-tauri/src/settings.rs) and what the settings window shows.
 * The island takes the few it needs from here. The window's own words and logic are in settings.window.ts, so the
 * island never loads them.
 */

import type { Format } from './clipboard'
import { langOf, type Lang } from './intent'
import { LOW } from './power'
import type { Hot } from './thermal'
import { AUTO } from './tuck'

export type Language = 'system' | 'en' | 'fr'
export type Rest = 'stays' | 'tucks'

/** The kinds whose rest the settings pick. The others always stay, as AUTO in tuck.ts has them. */
export const CHOSEN = ['music', 'timer', 'time'] as const
export type Chosen = (typeof CHOSEN)[number]

/** Sumi's four shortcuts, in Rust's order (src-tauri/src/bar.rs). */
export const SHORTCUTS = ['bar', 'clipboard', 'capture', 'actions'] as const
export type Which = (typeof SHORTCUTS)[number]

/** The battery levels the low peek may fire at (`LOWS` in settings.rs). Above `LOW`, a ring isn't red yet. */
export const LOWS = [10, 15, LOW] as const

/**
 * What the file holds (`Settings` in settings.rs). A shortcut left `null` is the first free one of its defaults.
 * `chime` is whether a timer that ends chimes, and `low` the battery level the low peek fires at. `heat` is whether a
 * part running hot peeks, and `hot` the temperature it peeks at, one of `HOTS` in thermal.ts, or `null` for each
 * part's own. `screen` is Windows' path for the screen the island sits on, or `null` to follow the main screen,
 * `unshared` whether the island keeps out of screen shares, `habits` whether the command bar learns from use,
 * `updates` whether Sumi asks GitHub for a newer version once a day, and `files` whether the command bar finds files
 * and folders by name, from an index Rust holds in memory.
 */
export interface Settings {
  language: Language
  tuck: Record<Chosen, Rest>
  shortcuts: Record<Which, string | null>
  colour: Format
  chime: boolean
  low: (typeof LOWS)[number]
  heat: boolean
  hot: Hot | null
  screen: string | null
  unshared: boolean
  habits: boolean
  updates: boolean
  files: boolean
}

export const DEFAULTS: Settings = {
  language: 'system',
  tuck: { music: AUTO.music, timer: AUTO.timer, time: AUTO.time },
  shortcuts: { bar: null, clipboard: null, capture: null, actions: null },
  colour: 'hex',
  chime: true,
  low: LOW,
  heat: true,
  hot: null,
  screen: null,
  unshared: false,
  habits: true,
  updates: true,
  files: false,
}

/**
 * A screen the island can sit on (`Screen` in island.rs): Windows' path for it, its own name or `''` when it gives
 * none, whether it is the main one, and its left, top, right and bottom in physical pixels, then its work area's.
 */
export interface Screen {
  id: string
  name: string
  main: boolean
  bounds: [number, number, number, number]
  work: [number, number, number, number]
}

/**
 * What the window shows (`View` in settings.rs): the settings, the shortcut each one got in `SHORTCUTS`' order,
 * whether Sumi starts with Windows, whether the clipboard history is on and whether one is kept, whether the
 * weather's yes is kept, the newer version GitHub gave if any, whether the Microsoft Store
 * installed this Sumi and updates it, every screen, and the path of the one the settings
 * pick while it is there.
 */
export interface View {
  settings: Settings
  keys: (string | null)[]
  startup: boolean
  clipboard: [boolean, boolean]
  weather: boolean
  update: string | null
  store: boolean
  version: string
  screens: Screen[]
  chosen: string | null
}

/** The island's language: the one picked, or else the browser's, which `?lang=` overrides as the site's frames do. */
export function langFor(language: Language, search: string, system: string): Lang {
  return language === 'system' ? langOf(search, system) : language
}

/** Two sliders on 16 units: the General page, and the command bar's chip that opens the window. */
export const SLIDERS = 'M3 4.5h10M3 11.5h10M6 2.5v4M10 9.5v4'
