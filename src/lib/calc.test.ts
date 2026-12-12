import { describe, expect, it } from 'vitest'
import { calculate, convert, evaluate, shown } from './calc'

describe('evaluate', () => {
  it('reads sums the way people type them', () => {
    expect(evaluate('12*7', 'en')).toBe(84)
    expect(evaluate('12 × 7', 'fr')).toBe(84)
    expect(evaluate('12 x 7', 'fr')).toBe(84)
    expect(evaluate('7 ÷ 2', 'fr')).toBe(3.5)
    expect(evaluate('2^10', 'en')).toBe(1024)
    expect(evaluate('3²', 'fr')).toBe(9)
    expect(evaluate('(1+2)*3', 'en')).toBe(9)
    expect(evaluate('2(3+4)', 'en')).toBe(14)
    expect(evaluate('-2^2', 'en')).toBe(-4)
    expect(evaluate('2^-1', 'en')).toBe(0.5)
    expect(evaluate('√16 + 1', 'fr')).toBe(5)
    expect(evaluate('5!', 'en')).toBe(120)
    expect(evaluate('=12*7', 'en')).toBe(84)
    expect(evaluate('12*7=', 'en')).toBe(84)
  })

  it('reads a comma as the decimal point, and English thousands', () => {
    expect(evaluate('1,5 * 2', 'fr')).toBe(3)
    expect(evaluate('1.5 * 2', 'fr')).toBe(3)
    expect(evaluate('1,000 * 2', 'en')).toBe(2000)
    expect(evaluate('1 000 * 2', 'fr')).toBe(2000)
  })

  it('takes a percentage of what it is added to or taken from', () => {
    expect(evaluate('80 + 20 %', 'fr')).toBe(96)
    expect(evaluate('200 - 10%', 'en')).toBe(180)
    expect(evaluate('20% * 50', 'en')).toBe(10)
    expect(evaluate('50%', 'en')).toBe(0.5)
    expect(evaluate('15 % de 80', 'fr')).toBe(12)
    expect(evaluate('15% of 80', 'en')).toBe(12)
    expect(evaluate("20 % d'1,5", 'fr')).toBeCloseTo(0.3)
  })

  it('leaves alone what isn’t a sum', () => {
    for (const line of ['42', '-5', '25m', '1h30', '14:30', 'discord', 'c++', '7zip', '+33 6 12 34 56 78', '2 3', '1/0', '(', 'pi'])
      expect(evaluate(line, 'fr'), line).toBeUndefined()
  })

  it('knows π, alone or beside a number', () => {
    expect(evaluate('2π', 'fr')).toBeCloseTo(6.283185307)
    expect(evaluate('pi * 2', 'en')).toBeCloseTo(6.283185307)
  })
})

describe('convert', () => {
  it('converts within a kind, in either language', () => {
    expect(convert('5 km en mi', 'fr')?.value).toBeCloseTo(3.10686, 4)
    expect(convert('5km in mi', 'en')).toMatchObject({ unit: 'mi' })
    expect(convert('1 mile to km', 'en')?.value).toBeCloseTo(1.609344)
    expect(convert('100 °F en °C', 'fr')?.value).toBeCloseTo(37.7778, 3)
    expect(convert('0 c to k', 'en')?.value).toBeCloseTo(273.15)
    expect(convert('2 h en min', 'fr')?.value).toBe(120)
    expect(convert('1 Go en Mio', 'fr')).toMatchObject({ unit: 'Mio' })
    expect(convert('1 gb in mb', 'en')).toMatchObject({ value: 1000, unit: 'MB' })
    expect(convert('5 in in cm', 'en')?.value).toBeCloseTo(12.7)
    expect(convert('1 fl oz en ml', 'fr')?.value).toBeCloseTo(29.5735, 3)
    expect(convert('1,5 kg en lb', 'fr')?.value).toBeCloseTo(3.30693, 4)
    expect(convert('1 jour en heures', 'fr')).toMatchObject({ value: 24, unit: 'h' })
  })

  it('names the unit in the reader’s language', () => {
    expect(convert('1 jour en j', 'fr')?.unit).toBe('j')
    expect(convert('1 day to d', 'en')?.unit).toBe('d')
    expect(convert('1 GB to MB', 'fr')?.unit).toBe('Mo')
  })

  it('refuses another kind, an unknown unit, or a timer’s name', () => {
    expect(convert('5 km en kg', 'fr')).toBeUndefined()
    expect(convert('5 minutes to midnight', 'en')).toBeUndefined()
    expect(convert('25m pâtes', 'fr')).toBeUndefined()
  })
})

describe('calculate', () => {
  it('shows a sum grouped, and copies it ungrouped', () => {
    expect(calculate('1234*1000', 'fr')).toEqual({ shown: '1 234 000', copied: '1234000' })
    expect(calculate('1234*1000', 'en')).toEqual({ shown: '1,234,000', copied: '1234000' })
    expect(calculate('1/3', 'fr')?.shown).toBe('0,3333333333')
    expect(calculate('0.1+0.2', 'en')?.shown).toBe('0.3')
  })

  it('shows a conversion with its unit, to five digits', () => {
    expect(calculate('5 km en mi', 'fr')).toEqual({ shown: '3,1069 mi', copied: '3,1069 mi' })
    expect(calculate('5 km in mi', 'en')).toEqual({ shown: '3.1069 mi', copied: '3.1069 mi' })
  })

  it('has nothing for a line that isn’t one', () => {
    expect(calculate('quelle heure est-il', 'fr')).toBeUndefined()
    expect(shown(-0, 'fr')).toBe('0')
  })
})
