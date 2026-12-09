// État partagé.
//
// `runtime.apply_filter` est rempli par main.js après le
// chargement du WASM ; les autres modules le lisent via ce module.

export const state = {
  originalData: null,
  currentFilter: null,
  filterChain: [],
  selectedFilterId: null,
  comparePct: 50,
};

export const runtime = {
  apply_filter: null,
  apply_filters: null,
};

export const PARAM_RANGES = {
  gray: null,
  invert: null,
  sobel: { min: 0, max: 255, value: 40, label: 'Seuil de contour (0–255)' },
  pixelate: { min: 1, max: 64, value: 16, label: 'Taille de bloc (1–64px)' },
  blur: { min: 1, max: 30, value: 20, label: 'Rayon (1–30px)' },
};

export const MAX_DIMENSION = 2048;
