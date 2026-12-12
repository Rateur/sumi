import { describe, expect, it } from 'vitest'
import { announce, keysOf, newsLine } from './welcome'

describe('keysOf', () => {
  it('splits the shortcut into keycaps, with Shift in French as on the keyboard', () => {
    expect(keysOf('Win+Alt+S', 'fr')).toEqual(['Win', 'Alt', 'S'])
    expect(keysOf('Alt+Shift+S', 'fr')).toEqual(['Alt', 'Maj', 'S'])
    expect(keysOf('Alt+Shift+S', 'en')).toEqual(['Alt', 'Shift', 'S'])
  })

  it('has no keys without a shortcut', () => {
    expect(keysOf(undefined, 'en')).toBeUndefined()
  })
})

describe('announce', () => {
  it('spells the shortcut out, then says what a right-click does', () => {
    expect(announce('Win+Alt+S', 'fr')).toBe(
      "Bienvenue dans Sumi. Ouvrez la barre de commande avec Windows + Alt + S. Clic droit sur l'île pour les réglages.",
    )
    expect(announce('Alt+Shift+S', 'en')).toBe(
      'Welcome to Sumi. Open the command bar with Alt + Shift + S. Right-click the island for its settings.',
    )
  })

  it('says only the right-click without a shortcut', () => {
    expect(announce(undefined, 'fr')).toBe("Bienvenue dans Sumi. Clic droit sur l'île pour les réglages.")
    expect(announce(undefined, 'en')).toBe('Welcome to Sumi. Right-click the island for its settings.')
  })
})

describe('newsLine', () => {
  it('names the release, not the patch, and says a click opens it', () => {
    expect(newsLine('0.13.2', 'fr')).toBe('Nouveau dans Sumi 0.13 : cliquez pour voir.')
    expect(newsLine('0.13.0', 'en')).toBe('New in Sumi 0.13: click to see.')
  })
})
