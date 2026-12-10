import { dom } from './dom.js';
import { PARAM_RANGES, state } from './state.js';

export function setup_export() {
  dom.btnDownload.addEventListener('click', () => {
    const filterSuffix = state.filterChain
      .map((step) => {
        const parameter = PARAM_RANGES[step.filter] ? `-${step.param}` : '';
        return `${step.filter}${parameter}${step.enabled ? '' : '-off'}`;
      })
      .join('-');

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
      link.download = `imgproc-${filterSuffix}.png`;
      link.click();

      setTimeout(() => URL.revokeObjectURL(url), 1000);
    }, 'image/png');
  });
}
