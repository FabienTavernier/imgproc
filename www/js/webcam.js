import { reset_benchmark_ui } from './benchmark.js';
import { reset_compare_visibility } from './compare.js';
import { ctx, ctxOriginal, dom } from './dom.js';
import { reset_slider } from './filters.js';
import { MAX_DIMENSION, state } from './state.js';

let stream = null;

function stop_stream() {
  stream?.getTracks().forEach((track) => {
    track.stop();
  });
  stream = null;
}

function fit_like_loader(width, height) {
  const longest = Math.max(width, height);
  if (longest <= MAX_DIMENSION) return { width, height };

  const scale = MAX_DIMENSION / longest;
  return {
    width: Math.max(1, Math.round(width * scale)),
    height: Math.max(1, Math.round(height * scale)),
  };
}

function finalize_capture(video) {
  const { width, height } = fit_like_loader(
    video.videoWidth,
    video.videoHeight,
  );

  dom.canvas.width = width;
  dom.canvas.height = height;
  dom.canvasOriginal.width = width;
  dom.canvasOriginal.height = height;

  ctx.drawImage(video, 0, 0, width, height);
  ctxOriginal.drawImage(video, 0, 0, width, height);

  state.originalData = ctx.getImageData(0, 0, width, height);

  // Reset
  state.currentFilter = null;
  dom.controls.forEach((b) => {
    b.classList.remove('active');
    b.setAttribute('aria-pressed', 'false');
  });
  dom.btnDownload.disabled = true;
  reset_compare_visibility();
  reset_benchmark_ui();
  reset_slider();
}

export function setup_webcam() {
  dom.btnCapture.disabled = true;

  dom.btnWebcam.addEventListener('click', async () => {
    dom.status.textContent = '';
    dom.btnCapture.disabled = true;

    try {
      stream = await navigator.mediaDevices.getUserMedia({
        video: { width: 1280, height: 720 },
      });
      dom.video.srcObject = stream;

      dom.dialog.showModal();

      dom.btnCapture.disabled = false;
    } catch (e) {
      // NotAllowedError (refus), NotFoundError (pas de caméra), etc.
      dom.status.textContent =
        e.name === 'NotAllowedError'
          ? 'Accès à la caméra refusé — autorisez-le dans les réglages du navigateur.'
          : 'Caméra indisponible.';

      dom.dialog.showModal();
    }
  });

  dom.btnCapture.addEventListener('click', () => {
    if (!stream) {
      return;
    }

    finalize_capture(dom.video);
    stop_stream();

    dom.dialog.close();
  });

  document.getElementById('btn-cancel-webcam').addEventListener('click', () => {
    stop_stream();
    dom.dialog.close();
  });

  // Fermeture par Échap (cancel natif du dialog)
  dom.dialog.addEventListener('close', stop_stream);
}
