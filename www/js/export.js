import { dom } from './dom.js';
import { PARAM_RANGES, state } from './state.js';

export function setup_export() {
  dom.btnDownload.addEventListener('click', () => {
    const range = PARAM_RANGES[state.currentFilter];
    const parameterSuffix = range ? `-${dom.paramSlider.value}` : '';

    dom.canvas.toBlob((blob) => {
      if (!blob) {
        alert(
          'Une erreur est survenue lors du téléchargement.\nMerci de recommencer ultérieurement.',
        );
        return;
      }

      const url = URL.createObjectURL(blob);
      const link = document.createElement('a');
      link.href = url;
      link.download = `imgproc-${state.currentFilter}${parameterSuffix}.png`;
      link.click();

      setTimeout(() => URL.revokeObjectURL(url), 1000);
    }, 'image/png');
  });
}
