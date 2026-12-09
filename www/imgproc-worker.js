let apply_filters = null;

self.onmessage = async (event) => {
  const { type } = event.data;

  if (type === 'init') {
    try {
      const mod = await import('./pkg/imgproc_wasm.js');
      await mod.default();

      apply_filters = mod.apply_filters;

      if (typeof apply_filters !== 'function') {
        throw new Error("export 'apply_filters' absent du module");
      }

      self.postMessage({ type: 'ready' });
    } catch (e) {
      self.postMessage({ type: 'error', phase: 'init', message: String(e) });
    }
    return;
  }

  if (type === 'filter') {
    if (!apply_filters) {
      self.postMessage({
        type: 'error',
        id: event.data.id,
        message: 'worker non initialisé — filtre reçu avant ready',
      });

      return;
    }

    const { id, filters, data, width, height } = event.data;

    try {
      const names = filters.map(({ filter }) => filter).join(',');
      const params = new Float64Array(filters.map(({ param }) => param));
      const out = apply_filters(names, params, data, width, height);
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
