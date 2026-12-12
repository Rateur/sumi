import { Spring } from './spring'

/** A box in px, by its edges: left, top, right, bottom. */
export type Box = [number, number, number, number]

/**
 * Seconds each edge of `from` takes to reach `to`. On each axis the edge on the side the ink travels leads, in `lead`
 * s, and the other trails, in `trail` s, so the ink stretches like a drop on the way and gathers as it lands. Ink that
 * only grows or shrinks on an axis moves both edges in `lead` s.
 */
export function paces(from: Box, to: Box, lead: number, trail: number): Box {
  const out: Box = [lead, lead, lead, lead]
  for (const [a, b] of [
    [0, 2],
    [1, 3],
  ] as const) {
    const travel = to[a] + to[b] - from[a] - from[b]
    if (Math.abs(travel) >= 2) out[travel > 0 ? a : b] = trail
  }
  return out
}

/** The corner radius of ink `w` × `h` px: a round drop up to 16 px, the screen's 4 px from 32 px, in between a blend. */
export function corner(w: number, h: number, rest = 4) {
  const small = Math.max(0, Math.min(w, h))
  const t = Math.min(1, Math.max(0, (small - 16) / 16))
  return small / 2 + (rest - small / 2) * t
}

/** The `clip-path` that cuts `box` out of the ink's layer, with rounded corners. */
export function clip([l, t, r, b]: Box, round: number) {
  const [w, h] = [Math.max(0, r - l), Math.max(0, b - t)]
  return `xywh(${l.toFixed(2)}px ${t.toFixed(2)}px ${w.toFixed(2)}px ${h.toFixed(2)}px round ${round.toFixed(2)}px)`
}

/**
 * Ink whose four edges are springs. `frame` draws each animation frame and may aim the ink somewhere else; the loop
 * runs only while an edge moves, so nothing runs at rest.
 */
export class Ink {
  readonly edges: Spring[]
  #raf = 0

  constructor(
    box: Box,
    readonly frame: (box: Box, now: number) => void,
  ) {
    this.edges = box.map((v) => new Spring(v))
  }

  get box(): Box {
    return this.edges.map((e) => e.value) as Box
  }

  get moving() {
    return this.#raf !== 0
  }

  /** Puts the ink on `box` at once and draws it. */
  jump(box: Box) {
    cancelAnimationFrame(this.#raf)
    this.#raf = 0
    this.edges.forEach((e, i) => e.jump(box[i]))
    this.frame(box, performance.now())
  }

  /** Heads for `box`, each edge in its own `seconds` and with its own `bounce` or one for all, keeping its speed. */
  to(box: Box, now: number, seconds: Box, bounce: number | Box) {
    this.edges.forEach((e, i) => e.target !== box[i] && e.to(box[i], seconds[i], typeof bounce === 'number' ? bounce : bounce[i], now))
    this.#raf ||= requestAnimationFrame(this.#tick)
  }

  /** Throws the ink up (negative) or down by `dy` px/s, as a drop leaves. */
  kick(dy: number, now: number) {
    this.edges[1].kick(dy, now)
    this.edges[3].kick(dy, now)
    this.#raf ||= requestAnimationFrame(this.#tick)
  }

  /** Whether every edge is within `px` of `box`. */
  near(box: Box, px: number) {
    return this.edges.every((e, i) => Math.abs(e.value - box[i]) < px)
  }

  #tick = (now: number) => {
    this.edges.forEach((e) => e.update(now))
    this.#raf = 0
    this.frame(this.box, now)
    if (!this.edges.every((e) => e.resting)) this.#raf ||= requestAnimationFrame(this.#tick)
  }
}
