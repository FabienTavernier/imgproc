import { reset_benchmark_ui } from './benchmark.js';
import { reset_compare_visibility } from './compare.js';
import { ctx, ctxOriginal, dom } from './dom.js';
import { render_chain, reset_slider } from './filters.js';
import { MAX_DIMENSION, state } from './state.js';

function fit_dimensions(width, height) {
  const longest = Math.max(width, height);
  if (longest <= MAX_DIMENSION) {
    return { width, height };
  }

  const scale = MAX_DIMENSION / longest;

  return {
    width: Math.max(1, Math.round(width * scale)),
    height: Math.max(1, Math.round(height * scale)),
  };
}

function show_image_error(message) {
  dom.fileInput.classList.add('is-invalid');

  dom.imageError.textContent = message;
  dom.imageError.hidden = false;
}

function draw_source(ctx, source, width, height, flipHorizontal) {
  if (!flipHorizontal) {
    ctx.drawImage(source, 0, 0, width, height);
    return;
  }

  // Miroir horizontal : origine à droite, échelle X inversée
  ctx.save();
  ctx.translate(width, 0);
  ctx.scale(-1, 1);
  ctx.drawImage(source, 0, 0, width, height);
  ctx.restore();
}

export function install_original(
  source,
  naturalWidth,
  naturalHeight,
  { flipHorizontal = false } = {},
) {
  const { width, height } = fit_dimensions(naturalWidth, naturalHeight);

  dom.canvas.width = width;
  dom.canvas.height = height;
  dom.canvasOriginal.width = width;
  dom.canvasOriginal.height = height;

  draw_source(ctx, source, width, height, flipHorizontal);
  draw_source(ctxOriginal, source, width, height, flipHorizontal);

  state.originalData = ctx.getImageData(0, 0, width, height);

  // Réinitialiser les contrôles
  state.currentFilter = null;
  state.filterChain = [];
  state.selectedFilterId = null;
  dom.controls.forEach((b) => {
    b.disabled = false;
  });

  dom.btnDownload.disabled = true;
  reset_compare_visibility();
  reset_benchmark_ui();
  reset_slider();
  render_chain();

  return { width, height };
}

export async function load_image(file) {
  dom.fileInput.classList.remove('is-invalid');

  dom.imageError.hidden = true;
  dom.imageError.textContent = '';

  if (!file.type.startsWith('image/')) {
    show_image_error("Le fichier sélectionné n'est pas une image.");
    return;
  }

  let bitmap;
  try {
    bitmap = await createImageBitmap(file);

    const { width, height } = install_original(
      bitmap,
      bitmap.width,
      bitmap.height,
    );

    dom.imageError.hidden = true;

    return { width, height };
  } catch (error) {
    console.error("Impossible de charger l'image :", error);
    show_image_error(
      'Impossible de charger cette image. Vérifiez que le fichier est valide.',
    );
  } finally {
    bitmap?.close();
  }
}

export function setup_loader() {
  dom.fileInput.addEventListener('change', () => {
    const file = dom.fileInput.files[0];
    dom.fileInput.value = '';

    if (file) {
      load_image(file);
    }
  });

  // Drag'n'Drop
  dom.dropZone.addEventListener('dragover', (event) => {
    event.preventDefault();
    event.dataTransfer.dropEffect = 'copy';
    dom.dropZone.classList.add('drag-over');
  });

  dom.dropZone.addEventListener('dragleave', (event) => {
    if (!event.relatedTarget || !dom.dropZone.contains(event.relatedTarget)) {
      dom.dropZone.classList.remove('drag-over');
    }
  });

  dom.dropZone.addEventListener('drop', (event) => {
    event.preventDefault();
    dom.dropZone.classList.remove('drag-over');

    const file = event.dataTransfer.files[0];
    if (file) {
      load_image(file);
    }
  });

  document.addEventListener('dragover', (event) => event.preventDefault());
  document.addEventListener('drop', (event) => event.preventDefault());
}
