// Ink on paper: pressing a Download button spreads diluted ink from the point pressed, and it dries where it is once
// let go. Only transform and opacity move, on the compositor; nothing runs at rest.

// A drop that wicks into paper spreads as √t (Lucas–Washburn): its radius follows the square root of the time.
const SPREAD = 'linear(0, 0.1 1%, 0.2 4%, 0.3 9%, 0.4 16%, 0.5 25%, 0.6 36%, 0.7 49%, 0.8 64%, 0.9 81%, 1)';
const DRY = 'cubic-bezier(0.2, 0, 0, 1)';
// Diluted ink, darker at its wet edge, where the paper pulls the water as it dries. One gradient, painted once.
const WASH = 'radial-gradient(closest-side, rgb(11 11 15 / 0.06), rgb(11 11 15 / 0.075) 80%, rgb(11 11 15 / 0.15) 95%, rgb(11 11 15 / 0))';

export function bloom(buttons: Iterable<HTMLElement>, reduce: boolean) {
	if (reduce) return;
	for (const el of buttons) {
		let ink: HTMLSpanElement | undefined;
		let size = 0;
		let held = false;
		// One layer per button, twice its diagonal wide, so from any point it reaches every corner.
		const layer = () => {
			if (ink) return ink;
			const r = el.getBoundingClientRect();
			size = 2 * Math.hypot(r.width, r.height);
			ink = document.createElement('span');
			ink.style.cssText = `position:absolute;left:0;top:0;z-index:-1;width:${size}px;height:${size}px;border-radius:50%;background:${WASH};opacity:0;pointer-events:none;will-change:transform,opacity`;
			// The ink lies on the paper and under the word: the button is its own stacking context.
			Object.assign(el.style, { position: 'relative', isolation: 'isolate', overflow: 'hidden' });
			el.append(ink);
			return ink;
		};
		const spread = (x: number, y: number) => {
			const s = layer();
			const r = el.getBoundingClientRect();
			s.style.translate = `${x - r.left - size / 2}px ${y - r.top - size / 2}px`;
			s.getAnimations().forEach((a) => a.cancel());
			// The style holds where each animation ends, so neither needs a fill and nothing is left once they finish.
			// No fade-in: each animation costs Chrome a few main-thread frames as it starts and ends, and at 4 % of its
			// size the ink is a faint dot anyway.
			s.style.opacity = '1';
			s.animate({ scale: [0.04, 1] }, { duration: 640, easing: SPREAD });
			held = true;
		};
		// Let go before the end, the ink keeps spreading as it dries.
		const dry = (ms: number) => {
			if (!held || !ink) return;
			held = false;
			ink.style.opacity = '0';
			ink.animate({ opacity: [1, 0] }, { duration: ms, easing: DRY });
		};
		const on = { passive: true };
		el.addEventListener('pointerdown', (e) => e.button === 0 && spread(e.clientX, e.clientY), on);
		el.addEventListener('pointerup', () => dry(520), on);
		el.addEventListener('pointerleave', () => dry(520), on);
		// A touch that turns into a scroll: gone quickly.
		el.addEventListener('pointercancel', () => dry(160), on);
		el.addEventListener(
			'keydown',
			(e) => {
				if (e.key !== 'Enter' || e.repeat) return;
				const r = el.getBoundingClientRect();
				spread(r.left + r.width / 2, r.top + r.height / 2);
			},
			on,
		);
		el.addEventListener('keyup', (e) => e.key === 'Enter' && dry(520), on);
		// Made while the page is idle, so its one paint is done before the first press.
		(window.requestIdleCallback ?? setTimeout)(layer);
	}
}
