let apply_filter = null;

self.onmessage = async (event) => {
  const { type } = event.data;

  if (type === 'init') {
    try {
      const mod = await import('./pkg/imgproc_wasm.js');
      await mod.default();

      apply_filter = mod.apply_filter;

      self.postMessage({ type: 'ready' });
    } catch (e) {
      self.postMessage({ type: 'error', phase: 'init', message: String(e) });
    }
    return;
  }

  if (type === 'filter') {
    if (!apply_filter) {
      self.postMessage({
        type: 'error',
        id: event.data.id,
        message: 'worker non initialisé — filtre reçu avant ready',
      });

      return;
    }

    const { id, filter, data, width, height, param } = event.data;

    try {
      const out = apply_filter(filter, data, width, height, param);
      const copy = new Uint8Array(out); // copie hors mémoire WASM

      self.postMessage(
        { type: 'result', id, data: copy.buffer, width, height },
        [copy.buffer],
      );
    } catch (e) {
      self.postMessage({ type: 'error', id, message: String(e) });
    }
  }
};
