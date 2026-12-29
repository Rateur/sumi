import type { Lang } from './intent'

/** What the welcome says, on the island and to a screen reader. */
export const WORDS = {
  fr: {
    hello: 'Bonjour',
    bar: 'Barre de commande',
    shift: 'Maj',
    welcome: 'Bienvenue dans Sumi.',
    open: 'Ouvrez la barre de commande avec',
    menu: "Clic droit sur l'île pour les réglages.",
  },
  en: {
    hello: 'Hello',
    bar: 'Command bar',
    shift: 'Shift',
    welcome: 'Welcome to Sumi.',
    open: 'Open the command bar with',
    menu: 'Right-click the island for its settings.',
  },
} satisfies Record<Lang, Record<string, string>>

/** The welcome's line after an update to another release: what's new in it, a click away. */
export function newsLine(version: string, lang: Lang): string {
  const release = version.split('.').slice(0, 2).join('.')
  return lang === 'fr' ? `Nouveau dans Sumi ${release} : cliquez pour voir.` : `New in Sumi ${release}: click to see.`
}

/** The line the island says once a newer Sumi is out: a click installs it. */
export function updateLine(version: string, lang: Lang): string {
  return lang === 'fr' ? `Sumi ${version} est là : cliquez pour l'installer.` : `Sumi ${version} is here: click to install.`
}

/** What the island says while it looks for an update and installs one. */
export const UPDATE_WORDS = {
  fr: {
    checking: 'Recherche de mises à jour…',
    current: 'Sumi est à jour',
    offline: 'Impossible de joindre GitHub',
    store: 'Le Microsoft Store met Sumi à jour',
    installing: (percent: number) => `Mise à jour… ${percent} %`,
    failed: 'Échec de la mise à jour',
  },
  en: {
    checking: 'Checking for updates…',
    current: 'Sumi is up to date',
    offline: "Couldn't reach GitHub",
    store: 'The Microsoft Store updates Sumi',
    installing: (percent: number) => `Updating… ${percent}%`,
    failed: 'Update failed',
  },
} as const

/** The keycaps for the shortcut Rust registered, as `Win+Alt+S`, in the reader's language. None without a shortcut. */
export function keysOf(shortcut: string | undefined, lang: Lang): string[] | undefined {
  return shortcut?.split('+').map((key) => (key === 'Shift' ? WORDS[lang].shift : key))
}

/** What a screen reader hears once: the welcome, the shortcut spelled out, and the right-click. */
export function announce(shortcut: string | undefined, lang: Lang): string {
  const words = WORDS[lang]
  const keys = keysOf(shortcut, lang)?.map((key) => (key === 'Win' ? 'Windows' : key))
  return [words.welcome, keys && `${words.open} ${keys.join(' + ')}.`, words.menu].filter(Boolean).join(' ')
}
