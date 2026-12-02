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

  if (type === 'ping') {
    self.postMessage({
      type: 'pong',
      hasApply: typeof apply_filter === 'function',
    });
  }
};
