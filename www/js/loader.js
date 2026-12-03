import { reset_benchmark_ui } from './benchmark.js';
import { reset_compare_visibility } from './compare.js';
import { ctx, ctxOriginal, dom } from './dom.js';
import { reset_slider } from './filters.js';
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

export async function load_image(file) {
  dom.fileInput.classList.remove('is-invalid');

  dom.imageError.hidden = true;
  dom.imageError.textContent = '';

  if (!file.type.startsWith('image/')) {
    dom.fileInput.classList.add('is-invalid');

    dom.imageError.textContent = "Le fichier sélectionné n'est pas une image.";
    dom.imageError.hidden = false;

    return;
  }

  let bitmap;
  try {
    bitmap = await createImageBitmap(file);

    const { width, height } = fit_dimensions(bitmap.width, bitmap.height);

    dom.canvas.width = width;
    dom.canvas.height = height;
    dom.canvasOriginal.width = width;
    dom.canvasOriginal.height = height;

    ctx.drawImage(bitmap, 0, 0, width, height);
    ctxOriginal.drawImage(bitmap, 0, 0, width, height);

    state.originalData = ctx.getImageData(
      0,
      0,
      dom.canvas.width,
      dom.canvas.height,
    );

    // Réinitialiser les contrôles
    state.currentFilter = null;
    dom.controls.forEach((b) => {
      b.classList.remove('active');
      b.setAttribute('aria-pressed', 'false');
    });

    dom.btnDownload.disabled = true;
    reset_compare_visibility();
    reset_benchmark_ui();

    reset_slider();
  } catch (error) {
    console.error("Impossible de charger l'image :", error);

    dom.fileInput.classList.add('is-invalid');

    dom.imageError.textContent =
      'Impossible de charger cette image. Vérifiez que le fichier est valide.';
    dom.imageError.hidden = false;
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
