const $ = (id) => document.getElementById(id);

export const dom = {
  canvas: $('canvas'),
  canvasOriginal: $('canvas-original'),
  compare: $('compare'),
  divider: $('compare-divider'),

  imageError: $('image-error'),
  fileInput: $('file-input'),
  dropZone: $('drop-zone'),

  btnWebcam: $('btn-webcam'),
  dialog: $('webcam-dialog'),
  video: $('webcam-video'),
  webcamStatus: $('webcam-status'),
  btnMirror: $('btn-mirror'),
  btnCapture: $('btn-capture'),
  btnCancel: $('btn-cancel-webcam'),

  btnDownload: $('btn-download'),
  filterChain: $('filter-chain'),
  filterChainEmpty: $('filter-chain-empty'),
  stepTemplate: $('filter-step-tpl'),
  paramSlider: $('range-input'),
  paramLabel: document.querySelector("label[for='range-input']"),
  paramOutput: document.querySelector("output[for='range-input']"),
  controls: Array.from(document.querySelectorAll('.controls-filters button')),

  benchmarkButton: $('btn-benchmark'),
  benchmarkRustOutput: $('benchmark-rust'),
  benchmarkJsOutput: $('benchmark-js'),
  benchmarkStatus: $('benchmark-status'),
};

export const ctx = dom.canvas.getContext('2d', { willReadFrequently: true });
export const ctxOriginal = dom.canvasOriginal.getContext('2d');
