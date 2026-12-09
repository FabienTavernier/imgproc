import { update_compare } from './compare.js';
import { ctx, dom } from './dom.js';
import { PARAM_RANGES, runtime, state } from './state.js';
import { compute_in_worker } from './worker-client.js';

let requestSeq = 0; // compteur d'ancienneté des requêtes
let lastApplied = 0; // id de la dernière requête réellement affichée
let workerBroken = false; // repli synchrone si le worker est indisponible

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

function current_filters() {
  return [{ filter: state.currentFilter, param: current_param() }];
}

function current_param() {
  const range = PARAM_RANGES[state.currentFilter];
  return range ? Number(dom.paramSlider.value) : 0;
}

function display_filtered(filtered, width, height) {
  ctx.putImageData(
    new ImageData(new Uint8ClampedArray(filtered), width, height),
    0,
    0,
  );
}

function apply_sync() {
  const filters = current_filters();
  const names = filters.map(({ filter }) => filter).join(',');
  const params = new Float64Array(filters.map(({ param }) => param));

  const filtered = runtime.apply_filters(
    names,
    params,
    new Uint8Array(state.originalData.data),
    dom.canvas.width,
    dom.canvas.height,
  );

  display_filtered(filtered, dom.canvas.width, dom.canvas.height);
}

export async function apply_current_filter() {
  if (!state.originalData || !state.currentFilter) {
    return;
  }

  if (workerBroken) {
    apply_sync();
    return;
  }

  const id = ++requestSeq;
  const { width, height } = dom.canvas;

  try {
    const msg = await compute_in_worker(
      current_filters(),
      new Uint8Array(state.originalData.data),
      width,
      height,
    );

    if (id <= lastApplied) {
      return; // une requête plus récente a déjà tranché
    }

    lastApplied = id;

    display_filtered(msg.data, msg.width, msg.height);
  } catch (e) {
    console.warn('Worker indisponible, repli synchrone :', e);
    workerBroken = true;
    apply_sync();
  }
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
