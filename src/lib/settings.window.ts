/**
 * The settings window's words, its rail's glyphs, the shortcut a key press records, and how the screen card names the
 * screens and draws their map. Only the window loads it.
 */

import { GLYPHS as ITEMS } from './clipboard'
import type { Lang } from './intent'
import { SLIDERS, type Screen } from './settings'
import { DRAWINGS } from './weather'

/** Where a screen is beside the main one: along the axis its centre is farther from the main one's. */
export function side(screen: Screen, main: Screen): 'left' | 'right' | 'upper' | 'lower' {
  const centre = ([left, top, right, bottom]: Screen['bounds']) => [(left + right) / 2, (top + bottom) / 2]
  const [[x, y], [mx, my]] = [centre(screen.bounds), centre(main.bounds)]
  if (Math.abs(x - mx) >= Math.abs(y - my)) return x < mx ? 'left' : 'right'
  return y < my ? 'upper' : 'lower'
}

/** A screen as the card names it: the main one as such, another by its own name or else by where it is, and its size. */
export function screenName(screen: Screen, screens: readonly Screen[], lang: Lang): [string, string] {
  const words = WORDS[lang].screens
  const main = screens.find((s) => s.main) ?? screens[0]
  const [left, top, right, bottom] = screen.bounds
  const name = screen === main ? words.main : screen.name || words[side(screen, main)]
  return [name, `${right - left} × ${bottom - top}`]
}

/**
 * The screen card: the line it says, whether it offers the screens, the one it checks and the one the island is on,
 * from every screen, the path the settings keep (`picked`) and the screen it names now (`chosen`). Following the main
 * screen checks it. A chosen screen that's missing checks none, still offers the others, and leaves the island on the
 * main one, as `pick` in island.rs does.
 */
export function screenCard(screens: readonly Screen[], picked: string | null, chosen: string | null) {
  const missing = picked !== null && chosen === null
  const line = missing ? 'missing' : screens.length < 2 ? 'one' : picked ? 'picked' : 'follows'
  const island = chosen ?? (screens.find((s) => s.main) ?? screens[0])?.id ?? ''
  return { line, offers: missing || screens.length > 1, checked: missing ? '' : island, island } as const
}

/** Half the map's gap between neighbours, and its smallest side, for the target size. */
const INSET = 2
const SMALLEST = 24

/**
 * The screen card's map: each screen where Windows arranges it, scaled to fit `width` × `height` px and centred, inset
 * so neighbours show a gap, and never under 24 px a side. `band` is the edge its work area leaves to the taskbar, none
 * when the taskbar hides itself, and `pill` how far across the screen the island's top centre is, from 0 to 1.
 */
export function screenMap(screens: readonly Screen[], width: number, height: number) {
  const [left, top] = [0, 1].map((i) => Math.min(...screens.map((s) => s.bounds[i])))
  const [right, bottom] = [2, 3].map((i) => Math.max(...screens.map((s) => s.bounds[i])))
  const scale = Math.min(width / (right - left), height / (bottom - top))
  const [x0, y0] = [(width - (right - left) * scale) / 2, (height - (bottom - top) * scale) / 2]
  return screens.map(({ id, main, bounds: [l, t, r, b], work: [wl, wt, wr, wb] }) => {
    const w = Math.max((r - l) * scale - 2 * INSET, SMALLEST)
    const h = Math.max((b - t) * scale - 2 * INSET, SMALLEST)
    return {
      id,
      main,
      x: Math.round(x0 + ((l + r) / 2 - left) * scale - w / 2),
      y: Math.round(y0 + ((t + b) / 2 - top) * scale - h / 2),
      w: Math.round(w),
      h: Math.round(h),
      band: wb < b ? 'bottom' : wt > t ? 'top' : wl > l ? 'left' : wr < r ? 'right' : null,
      pill: ((wl + wr) / 2 - l) / (r - l),
    }
  })
}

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

/** The nav's glyphs, and the units each is drawn on: the clipboard's and the weather's are the island's own. */
export const GLYPHS = {
  general: [SLIDERS, 16],
  activities: ['M4 3.5h8M5 7.5h6a2.5 2.5 0 0 1 0 5H5a2.5 2.5 0 0 1 0-5z', 16],
  command: ['M7 11.5a4.5 4.5 0 1 0 0-9 4.5 4.5 0 0 0 0 9zM10.5 10.5l3 3', 16],
  clipboard: [ITEMS.clip, 16],
  weather: [DRAWINGS.cloud, 24],
  news: ['M8 2.3c2.3 3 4.2 5.4 4.2 7.6a4.2 4.2 0 0 1-8.4 0c0-2.2 1.9-4.6 4.2-7.6z', 16],
  about: ['M8 14a6 6 0 1 0 0-12 6 6 0 0 0 0 12zM8 7.5v3.5M8 5.2v.1', 16],
} as const satisfies Record<string, readonly [string, number]>

export type Page = keyof typeof GLYPHS

/** The release the What's new page tells, and what it brings, each shown on the island above it. */
export const NEWS = { release: { en: '0.15 and 1.0', fr: '0.15 et de la 1.0' }, items: ['sites', 'pages', 'folder', 'files'] } as const

/** The capture's glyph, for the command bar page's preview of its shortcut: a frame and a cross. */
/** The list of actions' glyph, for the same preview: three dotted lines. */
export const ACTIONS = 'M3 4.5h.01M3 8h.01M3 11.5h.01M6 4.5h7M6 8h7M6 11.5h7'

export const CAPTURE =
  'M3 5.5V4a1 1 0 0 1 1-1h1.5M10.5 3H12a1 1 0 0 1 1 1v1.5M13 10.5V12a1 1 0 0 1-1 1h-1.5M5.5 13H4a1 1 0 0 1-1-1v-1.5M8 6.2v3.6M6.2 8h3.6'

export const WORDS = {
  en: {
    title: 'Sumi settings',
    pages: {
      general: 'General',
      activities: 'Activities',
      command: 'Command bar',
      clipboard: 'Clipboard',
      weather: 'Weather',
      news: 'What’s new',
      about: 'About',
    },
    minimize: 'Minimize',
    close: 'Close',
    startup: 'Start with Windows',
    startupRefused: 'Turned off in Windows. Turn it on in Task Manager, under Startup apps.',
    language: 'Language',
    languages: { system: 'System', en: 'English', fr: 'Français' },
    screen: 'Screen',
    mapMain: 'Main',
    hello: 'Hello',
    screens: {
      main: 'Main screen',
      left: 'Left screen',
      right: 'Right screen',
      upper: 'Upper screen',
      lower: 'Lower screen',
    },
    lines: {
      follows: 'The island follows your main screen.',
      picked: 'When this screen is unplugged, the island moves to the main screen. The island comes back with this screen.',
      missing: 'The screen you chose isn’t connected. Until it is, the island is on the main screen.',
      one: 'Plug in a second screen to choose where the island sits.',
    },
    unshared: 'Hide from screen sharing',
    unsharedFor: 'Keeps the island out of screen shares, recordings and screenshots.',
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
    bar: 'Timer, app, question…',
    which: { bar: 'Open the command bar', clipboard: 'Clipboard history', capture: 'Capture', actions: 'Every action' },
    none: 'None',
    press: 'Press keys',
    escape: 'Esc to cancel.',
    colon: ': ',
    taken: 'Already taken',
    invalid: 'Ctrl, Alt or Win, then a letter, a digit, F1 to F12 or Space',
    habits: 'Learn from your habits',
    habitsFor: 'What you pick for a line comes first, and the empty bar offers what you use at this hour. Encrypted on this PC. Turned off, it’s all forgotten.',
    files: 'Search my files',
    filesFor: 'f report or folder Projects in the bar finds them in your Desktop, Documents, Downloads, Pictures, Music and Videos. The names stay in memory, never written. Turned off, they’re dropped.',
    history: 'Clipboard history',
    on: 'On. Encrypted on this PC.',
    off: 'Off. Turn it on from the command bar.',
    pause: 'Pause',
    clear: 'Clear',
    clearAll: 'Clear the history',
    cleared: 'Deletes every item.',
    sample: 'Meeting Thursday at 2 pm, map room',
    format: 'Colour format',
    formatFor: 'For a colour you click during a capture.',
    city: 'Your city and your yes',
    kept: 'Kept on this PC, encrypted.',
    nothing: 'Nothing kept.',
    forget: 'Forget',
    news: {
      title: (release: string) => `New in ${release}`,
      start: 'Getting started',
      try: 'Try it',
      items: {
        sites: ['Websites and paths', 'Type github.com or ~\\Downloads in the bar: Enter opens it. A program or a script is only shown in its folder, never run.'],
        pages: ['Windows Settings by name', 'Type bluetooth, sound settings or night light: Enter opens that page of Windows’ Settings.'],
        folder: ['Where an app lives', 'Hold Ctrl on an app or a path: Ctrl+Enter shows its file in its folder.'],
        files: ['Your files by name', 'Turn on Search my files on the Command bar page, then type f report. The names stay in memory, never written.'],
      },
      sample: { site: 'github.com', page: 'bluetooth', app: 'discord', file: 'f report' },
      chips: { site: 'Open github.com', page: 'Settings · Bluetooth & devices', folder: 'Folder · Discord', file: 'Open report.pdf' },
    },
    licence: 'Free and open source, MIT licence.',
    code: 'Source code',
    bug: 'Report a bug',
    updates: {
      title: 'Updates',
      daily: 'Sumi checks GitHub once a day.',
      store: 'The Microsoft Store updates Sumi by itself.',
      asked: 'Checked only when you ask.',
      checking: 'Checking…',
      current: 'Sumi is up to date.',
      offline: 'Couldn’t reach GitHub.',
      found: (version: string) => `Sumi ${version} is ready.`,
      installing: (percent: number) => `Updating… ${percent}%`,
      failed: 'The update failed. Try again.',
      check: 'Check now',
      install: 'Install',
      auto: 'Check every day',
      autoFor: 'GitHub sees your IP address. An update is checked against Sumi’s own key before it installs.',
    },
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
      news: 'Nouveautés',
      about: 'À propos',
    },
    minimize: 'Réduire',
    close: 'Fermer',
    startup: 'Lancer avec Windows',
    startupRefused: 'Désactivé dans Windows. Réactivez-le dans le Gestionnaire des tâches, sous Applications de démarrage.',
    language: 'Langue',
    languages: { system: 'Système', en: 'English', fr: 'Français' },
    screen: 'Écran',
    mapMain: 'Principal',
    hello: 'Bonjour',
    screens: {
      main: 'Écran principal',
      left: 'Écran de gauche',
      right: 'Écran de droite',
      upper: 'Écran du haut',
      lower: 'Écran du bas',
    },
    lines: {
      follows: 'L’île suit votre écran principal.',
      picked: 'Quand cet écran est débranché, l’île passe sur l’écran principal. L’île revient dès qu’il est rebranché.',
      missing: 'L’écran choisi n’est pas branché. En attendant, l’île est sur l’écran principal.',
      one: 'Branchez un second écran pour choisir où se trouve l’île.',
    },
    unshared: 'Masquer lors du partage d’écran',
    unsharedFor: 'L’île n’apparaît ni dans les partages d’écran, ni dans les enregistrements, ni sur les captures d’écran.',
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
    bar: 'Minuteur, app, question…',
    which: { bar: 'Ouvrir la barre de commande', clipboard: 'Historique du presse-papiers', capture: 'Capture', actions: 'Toutes les actions' },
    none: 'Aucun',
    press: 'Appuyez sur les touches',
    escape: 'Échap pour annuler.',
    colon: ' : ',
    taken: 'Déjà pris',
    invalid: 'Ctrl, Alt ou Win, puis une lettre, un chiffre, F1 à F12 ou Espace',
    habits: 'Apprendre de vos habitudes',
    habitsFor: 'Ce que vous choisissez pour une ligne passe en premier, et la barre vide propose ce que vous utilisez à cette heure-ci. Chiffré sur ce PC. Désactivé, tout est oublié.',
    files: 'Chercher dans mes fichiers',
    filesFor: '« f rapport » ou « dossier Projets » dans la barre les trouve dans votre Bureau, vos Documents, Téléchargements, Images, Musique et Vidéos. Les noms restent en mémoire, jamais écrits. Désactivé, ils sont oubliés.',
    history: 'Historique du presse-papiers',
    on: 'Activé. Chiffré sur ce PC.',
    off: 'Désactivé. Activez-le depuis la barre de commande.',
    pause: 'Mettre en pause',
    clear: 'Effacer',
    clearAll: 'Effacer l’historique',
    cleared: 'Supprime tous les éléments.',
    sample: 'Rendez-vous jeudi à 14 h, salle des cartes',
    format: 'Format des couleurs',
    formatFor: 'Pour une couleur cliquée pendant une capture.',
    city: 'Votre ville et votre accord',
    kept: 'Gardés sur ce PC, chiffrés.',
    nothing: 'Rien n’est gardé.',
    forget: 'Oublier',
    news: {
      title: (release: string) => `Nouveautés de la ${release}`,
      start: 'Prise en main',
      try: 'Essayer',
      items: {
        sites: ['Sites et chemins', 'Tapez github.com ou ~\\Téléchargements dans la barre : Entrée l’ouvre. Un programme ou un script est seulement montré dans son dossier, jamais lancé.'],
        pages: ['Les Paramètres par leur nom', 'Tapez bluetooth, paramètres du son ou éclairage nocturne : Entrée ouvre cette page des Paramètres de Windows.'],
        folder: ['Où se trouve une app', 'Tenez Ctrl sur une app ou un chemin : Ctrl+Entrée montre son fichier dans son dossier.'],
        files: ['Vos fichiers par leur nom', 'Activez Chercher dans mes fichiers à la page Barre de commande, puis tapez f rapport. Les noms restent en mémoire, jamais écrits.'],
      },
      sample: { site: 'github.com', page: 'bluetooth', app: 'discord', file: 'f rapport' },
      chips: { site: 'Ouvrir github.com', page: 'Paramètres · Bluetooth et appareils', folder: 'Dossier · Discord', file: 'Ouvrir rapport.pdf' },
    },
    licence: 'Gratuit et open source, licence MIT.',
    code: 'Code source',
    bug: 'Signaler un bug',
    updates: {
      title: 'Mises à jour',
      daily: 'Sumi vérifie sur GitHub une fois par jour.',
      store: 'Le Microsoft Store met Sumi à jour tout seul.',
      asked: 'Vérifiées seulement quand vous le demandez.',
      checking: 'Recherche…',
      current: 'Sumi est à jour.',
      offline: 'Impossible de joindre GitHub.',
      found: (version: string) => `Sumi ${version} est prête.`,
      installing: (percent: number) => `Mise à jour… ${percent} %`,
      failed: 'La mise à jour a échoué. Réessayez.',
      check: 'Rechercher',
      install: 'Installer',
      auto: 'Vérifier chaque jour',
      autoFor: 'GitHub voit votre adresse IP. Une mise à jour est vérifiée avec la clé de Sumi avant d’être installée.',
    },
    reset: 'Tout réinitialiser',
    resetButton: 'Réinitialiser',
    done: 'Réinitialisé.',
    undo: 'Annuler',
  },
} satisfies Record<Lang, unknown>
