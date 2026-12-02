import { dom } from './dom.js';
import { state } from './state.js';

export function update_compare(pct) {
  state.comparePct = Math.min(100, Math.max(0, pct));

  dom.canvasOriginal.style.clipPath = `inset(0 ${100 - state.comparePct}% 0 0)`;
  dom.divider.style.left = `${state.comparePct}%`;
  dom.divider.setAttribute('aria-valuenow', Math.round(state.comparePct));
}

// Masqué à l'init et à chaque nouvelle image ; révélé au premier filtre.
export function reset_compare_visibility() {
  dom.compare.classList.remove('enabled');
}

export function setup_compare() {
  // Slider drag
  dom.divider.addEventListener('pointerdown', (event) => {
    dom.divider.setPointerCapture(event.pointerId);
  });

  dom.divider.addEventListener('pointermove', (event) => {
    if (!dom.divider.hasPointerCapture(event.pointerId)) {
      return;
    }

    const rect = dom.canvas.getBoundingClientRect();
    update_compare(((event.clientX - rect.left) / rect.width) * 100);
  });

  // Clavier
  dom.divider.addEventListener('keydown', (event) => {
    if (event.key !== 'ArrowLeft' && event.key !== 'ArrowRight') {
      return;
    }

    event.preventDefault();

    const step = event.shiftKey ? 10 : 2;

    if (event.key === 'ArrowLeft') {
      update_compare(state.comparePct - step);
    }

    if (event.key === 'ArrowRight') {
      update_compare(state.comparePct + step);
    }
  });
}
