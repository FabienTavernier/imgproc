import { update_compare } from './compare.js';
import { ctx, dom } from './dom.js';
import { PARAM_RANGES, runtime, state } from './state.js';
import { compute_in_worker } from './worker-client.js';

let requestSeq = 0; // compteur d'ancienneté
let lastApplied = 0;

export function reset_slider(message = 'Paramètre (en fonction du filtre)') {
  dom.paramSlider.disabled = true;
  dom.paramSlider.value = 0;
  dom.paramSlider.style.setProperty('--range-progress', 0);

  dom.paramLabel.textContent = message;
  dom.paramOutput.textContent = '';

  update_compare(50);
}

function update_slider() {
  const min = Number(dom.paramSlider.min || 0);
  const max = Number(dom.paramSlider.max || 100);

  dom.paramSlider.style.setProperty(
    '--range-progress',
    (dom.paramSlider.value - min) / (max - min),
  );

  dom.paramOutput.textContent = dom.paramSlider.value;
}

function configure_slider() {
  const range = PARAM_RANGES[state.currentFilter];

  if (!range) {
    reset_slider('Pas de paramètre disponible');
    return;
  }

  dom.paramSlider.disabled = false;
  dom.paramSlider.min = range.min;
  dom.paramSlider.max = range.max;
  dom.paramSlider.value = range.value;

  if (dom.paramLabel) {
    dom.paramLabel.textContent = range.label;
  }

  if (dom.paramOutput) {
    dom.paramOutput.textContent = dom.paramSlider.value;
  }

  update_slider();
}

function compute_filtered() {
  const range = PARAM_RANGES[state.currentFilter];
  const param = range ? Number(dom.paramSlider.value) : 0;

  const filtered = runtime.apply_filter(
    state.currentFilter,
    new Uint8Array(state.originalData.data), // copie
    dom.canvas.width,
    dom.canvas.height,
    param,
  );

  return { filtered, width: dom.canvas.width, height: dom.canvas.height };
}

export async function apply_current_filter() {
  if (!state.originalData || !state.currentFilter) {
    return;
  }

  const id = ++requestSeq;
  const { width, height } = dom.canvas;

  const range = PARAM_RANGES[state.currentFilter];
  const param = range ? Number(dom.paramSlider.value) : 0;

  const msg = await compute_in_worker(
    state.currentFilter,
    new Uint8Array(state.originalData.data),
    width,
    height,
    param,
  );

  if (id <= lastApplied) {
    return; // une requête plus récente a déjà tranché
  }

  lastApplied = id;

  ctx.putImageData(
    new ImageData(new Uint8ClampedArray(msg.data), msg.width, msg.height),
    0,
    0,
  );
}

export function setup_filters() {
  dom.controls.forEach((btn) => {
    btn.addEventListener('click', () => {
      dom.controls.forEach((b) => {
        const active = b === btn;
        b.classList.toggle('active', active);
        b.setAttribute('aria-pressed', active);
      });

      state.currentFilter = btn.dataset.filter;
      configure_slider();
      apply_current_filter();

      // Afficher le comparateur
      dom.compare.classList.add('enabled');

      // Activer le bouton de téléchargement
      dom.btnDownload.disabled = false;
    });
  });

  dom.paramSlider.addEventListener('input', () => {
    update_slider();
    apply_current_filter();
  });
}
