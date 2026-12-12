/** The settings window's words, its rail's glyphs, and the shortcut a key press records. Only the window loads it. */

import { GLYPHS as ITEMS } from './clipboard'
import type { Lang } from './intent'
import { SLIDERS } from './settings'
import { DRAWINGS } from './weather'

const MODIFIERS = new Set(['Control', 'Alt', 'AltGraph', 'Shift', 'Meta', 'OS'])

/**
 * A key press as Sumi writes a shortcut, `Win+Alt+S`. Nothing while only modifiers are down, and `false` for a press
 * that can't be one: it needs Win, Ctrl or Alt, so typing never sets it off, and a letter, a digit, F1 to F12 or
 * Space. A letter is the one the layout types, as Windows' hotkeys read it; a digit is the key, as AZERTY's row has
 * them unshifted.
 */
export function recorded(
  e: Pick<KeyboardEvent, 'key' | 'code' | 'ctrlKey' | 'altKey' | 'shiftKey' | 'metaKey'>,
): string | false | undefined {
  if (MODIFIERS.has(e.key)) return
  const key = /^[a-z]$/i.test(e.key)
    ? e.key.toUpperCase()
    : /^(?:Key[A-Z]|Digit\d)$/.test(e.code)
      ? e.code.at(-1)
      : /^(?:F[1-9]|F1[0-2]|Space)$/.test(e.code)
        ? e.code
        : undefined
  if (!key || !(e.metaKey || e.ctrlKey || e.altKey)) return false
  const held = [e.metaKey && 'Win', e.ctrlKey && 'Ctrl', e.altKey && 'Alt', e.shiftKey && 'Shift']
  return [...held.filter(Boolean), key].join('+')
}

/** The rail's glyphs, and the units each is drawn on: the clipboard's and the weather's are the island's own. */
export const GLYPHS = {
  general: [SLIDERS, 16],
  activities: ['M4 3.5h8M5 7.5h6a2.5 2.5 0 0 1 0 5H5a2.5 2.5 0 0 1 0-5z', 16],
  command: ['M7 11.5a4.5 4.5 0 1 0 0-9 4.5 4.5 0 0 0 0 9zM10.5 10.5l3 3', 16],
  clipboard: [ITEMS.clip, 16],
  weather: [DRAWINGS.cloud, 24],
  about: ['M8 14a6 6 0 1 0 0-12 6 6 0 0 0 0 12zM8 7.5v3.5M8 5.2v.1', 16],
} as const satisfies Record<string, readonly [string, number]>

export type Page = keyof typeof GLYPHS

export const WORDS = {
  en: {
    title: 'Sumi settings',
    pages: {
      general: 'General',
      activities: 'Activities',
      command: 'Command bar',
      clipboard: 'Clipboard',
      weather: 'Weather',
      about: 'About',
    },
    minimize: 'Minimize',
    close: 'Close',
    startup: 'Start with Windows',
    language: 'Language',
    languages: { system: 'System', en: 'English', fr: 'Français' },
    atRestTitle: 'At rest',
    atRest: 'After 10 s at rest, the island stays or tucks itself into a line at the top of the screen.',
    chosen: { music: 'Music', timer: 'Running timer', time: 'Time' },
    rests: { stays: 'Stays visible', tucks: 'Tucks itself away' },
    always: 'A call, the microphone dot and a timer that rings always stay visible.',
    timer: 'Timer',
    chime: 'Chime when a timer ends',
    chimeFor: 'Every 10 s for a minute, at the volume Windows gives Sumi.',
    battery: 'Battery',
    low: 'Low battery warning',
    lowFor: 'For the PC and Bluetooth devices.',
    temperatures: 'Temperatures',
    heat: 'Overheating warning',
    heatFor: 'For the graphics card and the drives. Sumi reads them once a minute while it is on.',
    hot: 'Warn at',
    hotFor: 'Recommended: the limit each part gives, or 85 °C for a graphics card and 70 °C for a drive.',
    recommended: 'Recommended',
    shortcuts: 'Shortcuts',
    which: { bar: 'Open the command bar', clipboard: 'Clipboard history', capture: 'Capture' },
    none: 'None',
    press: 'Press keys',
    escape: 'Esc to cancel.',
    colon: ': ',
    taken: 'Already taken',
    invalid: 'Ctrl, Alt or Win, then a letter or a digit',
    history: 'Clipboard history',
    on: 'On. Encrypted on this PC.',
    off: 'Off. Turn it on from the command bar.',
    pause: 'Pause',
    clear: 'Clear',
    clearAll: 'Clear the history',
    cleared: 'Deletes every item.',
    format: 'Colour format',
    formatFor: 'For a colour you click during a capture.',
    city: 'Your city and your yes',
    kept: 'Kept on this PC, encrypted.',
    nothing: 'Nothing kept.',
    forget: 'Forget',
    licence: 'Free and open source, MIT licence.',
    code: 'Source code',
    bug: 'Report a bug',
    reset: 'Reset all',
    resetButton: 'Reset',
    done: 'Reset.',
    undo: 'Undo',
  },
  fr: {
    title: 'Réglages de Sumi',
    pages: {
      general: 'Général',
      activities: 'Activités',
      command: 'Barre de commande',
      clipboard: 'Presse-papiers',
      weather: 'Météo',
      about: 'À propos',
    },
    minimize: 'Réduire',
    close: 'Fermer',
    startup: 'Lancer avec Windows',
    language: 'Langue',
    languages: { system: 'Système', en: 'English', fr: 'Français' },
    atRestTitle: 'Au repos',
    atRest: 'Après 10 s au repos, l’île reste visible ou se range en un trait en haut de l’écran.',
    chosen: { music: 'Musique', timer: 'Minuteur en cours', time: 'Heure' },
    rests: { stays: 'Reste visible', tucks: 'Se range seule' },
    always: 'Un appel, le point du micro et un minuteur qui sonne restent toujours visibles.',
    timer: 'Minuteur',
    chime: 'Carillon à la fin d’un minuteur',
    chimeFor: 'Toutes les 10 s pendant une minute, au volume que Windows donne à Sumi.',
    battery: 'Batterie',
    low: 'Alerte de batterie faible',
    lowFor: 'Pour le PC et les appareils Bluetooth.',
    temperatures: 'Températures',
    heat: 'Alerte de surchauffe',
    heatFor: 'Pour la carte graphique et les SSD. Sumi les lit une fois par minute tant qu’elle est activée.',
    hot: 'Alerter à',
    hotFor: 'Recommandé : la limite que donne chaque pièce, ou 85 °C pour une carte graphique et 70 °C pour un SSD.',
    recommended: 'Recommandé',
    shortcuts: 'Raccourcis',
    which: { bar: 'Ouvrir la barre de commande', clipboard: 'Historique du presse-papiers', capture: 'Capture' },
    none: 'Aucun',
    press: 'Appuyez sur les touches',
    escape: 'Échap pour annuler.',
    colon: ' : ',
    taken: 'Déjà pris',
    invalid: 'Ctrl, Alt ou Win, puis une lettre ou un chiffre',
    history: 'Historique du presse-papiers',
    on: 'Activé. Chiffré sur ce PC.',
    off: 'Désactivé. Activez-le depuis la barre de commande.',
    pause: 'Mettre en pause',
    clear: 'Effacer',
    clearAll: 'Effacer l’historique',
    cleared: 'Supprime tous les éléments.',
    format: 'Format des couleurs',
    formatFor: 'Pour une couleur cliquée pendant une capture.',
    city: 'Votre ville et votre accord',
    kept: 'Gardés sur ce PC, chiffrés.',
    nothing: 'Rien n’est gardé.',
    forget: 'Oublier',
    licence: 'Gratuit et open source, licence MIT.',
    code: 'Code source',
    bug: 'Signaler un bug',
    reset: 'Tout réinitialiser',
    resetButton: 'Réinitialiser',
    done: 'Réinitialisé.',
    undo: 'Annuler',
  },
} satisfies Record<Lang, unknown>
