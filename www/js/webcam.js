import { dom } from './dom.js';
import { install_original } from './loader.js';

let stream = null;

function stop_stream() {
  stream?.getTracks().forEach((track) => {
    track.stop();
  });
  stream = null;
}

export function setup_webcam() {
  dom.btnCapture.disabled = true;

  dom.btnWebcam.addEventListener('click', async () => {
    dom.webcamStatus.textContent = '';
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
      dom.webcamStatus.textContent =
        e.name === 'NotAllowedError'
          ? 'Accès à la caméra refusé — autorisez-le dans les réglages du navigateur.'
          : 'Caméra indisponible.';

      dom.dialog.showModal();
    }
  });

  dom.btnCapture.addEventListener('click', () => {
    if (!stream || dom.video.videoWidth === 0) {
      return;
    }

    install_original(dom.video, dom.video.videoWidth, dom.video.videoHeight);
    dom.dialog.close();
  });

  dom.btnCancel.addEventListener('click', () => {
    dom.dialog.close();
  });

  // Fermeture par Échap (cancel natif du dialog)
  dom.dialog.addEventListener('close', stop_stream);
}
