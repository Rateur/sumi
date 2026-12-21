import { choices, fold, type App, type Choice, type Lang, type Options } from './intent'
import { LIST } from './shapes'

/**
 * What the command bar does, listed by `?` and Win+Alt+A, without the DOM: each action's name and a line that does it.
 * Enter on one that needs nothing more runs it; on the others, such as a timer's length or a city, it puts the line
 * in the bar to try. Each line is read through the bar's own rules as the list opens, so an action that can't happen
 * now, a running timer's pause with none running, isn't listed.
 */

interface Action {
  kind: Choice['kind']
  name: Record<Lang, string>
  line: Record<Lang, string>
  /** Enter runs it, rather than putting its line in the bar. */
  runs?: true
}

const ACTIONS: readonly Action[] = [
  { kind: 'timer', name: { fr: 'Minuteur', en: 'Timer' }, line: { fr: '25m', en: '25m' } },
  { kind: 'pause', name: { fr: 'Mettre le minuteur en pause', en: 'Pause the timer' }, line: { fr: 'pause', en: 'pause' }, runs: true },
  { kind: 'resume', name: { fr: 'Reprendre le minuteur', en: 'Resume the timer' }, line: { fr: 'reprendre', en: 'resume' }, runs: true },
  { kind: 'stop', name: { fr: 'Arrêter le minuteur', en: 'Stop the timer' }, line: { fr: 'stop', en: 'stop' }, runs: true },
  // The app's line is the one you open most, or the first app's name: see `actions`.
  { kind: 'app', name: { fr: 'Ouvrir une app', en: 'Open an app' }, line: { fr: '', en: '' } },
  { kind: 'site', name: { fr: 'Ouvrir un site', en: 'Open a website' }, line: { fr: 'sumi-island.com', en: 'sumi-island.com' } },
  { kind: 'weather', name: { fr: 'Météo', en: 'Weather' }, line: { fr: 'météo', en: 'weather' } },
  { kind: 'battery', name: { fr: 'Batteries', en: 'Batteries' }, line: { fr: 'batterie', en: 'battery' }, runs: true },
  { kind: 'temperature', name: { fr: 'Températures', en: 'Temperatures' }, line: { fr: 'temp', en: 'temp' }, runs: true },
  { kind: 'usage', name: { fr: 'Utilisation du PC', en: 'PC usage' }, line: { fr: 'cpu', en: 'cpu' }, runs: true },
  { kind: 'clock', name: { fr: 'Heure', en: 'Time' }, line: { fr: 'heure', en: 'time' }, runs: true },
  { kind: 'calc', name: { fr: 'Calcul', en: 'Calculation' }, line: { fr: '12*7', en: '12*7' } },
  { kind: 'calc', name: { fr: 'Conversion', en: 'Conversion' }, line: { fr: '5 km en mi', en: '5 km in mi' } },
  { kind: 'large', name: { fr: 'En grand', en: 'Big type' }, line: { fr: 'grand bonjour', en: 'large hello' } },
  { kind: 'clipboard', name: { fr: 'Historique du presse-papiers', en: 'Clipboard history' }, line: { fr: 'presse-papiers', en: 'clipboard' }, runs: true },
  { kind: 'capture', name: { fr: 'Capture', en: 'Capture' }, line: { fr: 'capture', en: 'capture' }, runs: true },
  { kind: 'settings', name: { fr: 'Réglages de Sumi', en: 'Sumi settings' }, line: { fr: 'réglages', en: 'settings' }, runs: true },
  { kind: 'page', name: { fr: 'Une page des Paramètres de Windows', en: 'A Windows Settings page' }, line: { fr: 'bluetooth', en: 'bluetooth' }, runs: true },
  { kind: 'update', name: { fr: 'Mises à jour', en: 'Updates' }, line: { fr: 'mises à jour', en: 'updates' }, runs: true },
  { kind: 'ask', name: { fr: 'Poser une question', en: 'Ask a question' }, line: { fr: 'pourquoi le ciel est bleu', en: 'why is the sky blue' } },
]

/** An action as the list shows it: its name, the line that does it, what Enter on that line does, and whether it runs. */
export interface ActionRow<A extends App> {
  name: string
  line: string
  choice: Choice<A>
  runs: boolean
}

/** Every action the bar can do now, in the list's order. `app` is a line that opens an app, if one is known. */
export function actions<A extends App>(options: Options<A>, app?: string): ActionRow<A>[] {
  const { lang } = options
  return ACTIONS.flatMap(({ kind, name, line, runs }) => {
    const typed = kind === 'app' ? (app ?? options.apps[0]?.name ?? '') : line[lang]
    const choice = typed ? choices(typed, options)[0] : undefined
    return choice?.kind === kind ? [{ name: name[lang], line: typed, choice, runs: !!runs }] : []
  })
}

/** The actions whose name or line holds every word typed, folded. */
export function filtered<A extends App>(list: readonly ActionRow<A>[], query: string): ActionRow<A>[] {
  const words = fold(query).split(' ').filter(Boolean)
  return list.filter((a) => words.every((w) => fold(`${a.name} ${a.line}`).includes(w)))
}

/** How many rows the list shows: the matches, or the quiet line when there are none, at most five. */
export const actionRows = (matches: number) => Math.max(1, Math.min(LIST.rows, matches))

export const ACTION_WORDS = {
  fr: {
    search: 'Rechercher une action',
    count: (n: number) => `${n} actions`,
    of: (n: number, all: number) => `${n} sur ${all}`,
    none: (q: string) => `Aucune action pour « ${q} »`,
    run: 'Ouvrir',
    try: 'Essayer',
    help: 'Flèches pour choisir, Entrée pour ouvrir, Échap pour fermer.',
  },
  en: {
    search: 'Search actions',
    count: (n: number) => `${n} actions`,
    of: (n: number, all: number) => `${n} of ${all}`,
    none: (q: string) => `No action for “${q}”`,
    run: 'Open',
    try: 'Try',
    help: 'Arrows to choose, Enter to open, Esc to close.',
  },
} as const
