import { setup_benchmark } from './benchmark.js';
import { setup_compare } from './compare.js';
import { dom } from './dom.js';
import { setup_export } from './export.js';
import { setup_filters } from './filters.js';
import { setup_loader } from './loader.js';
import { runtime } from './state.js';

import { report_module_failure, run_tests } from './tests.js';

const worker = new Worker(new URL('../imgproc-worker.js', import.meta.url), {
  type: 'module',
});
worker.addEventListener('message', (e) => console.log('worker:', e.data));
worker.addEventListener('error', (e) =>
  console.error('worker error:', e.message),
);
worker.postMessage({ type: 'init' });
setTimeout(() => worker.postMessage({ type: 'ping' }), 0);

const buf = new Uint8Array([1, 2, 3, 4]).buffer;
console.log('avant :', buf.byteLength); // 4
worker.postMessage({ type: 'echo', buf }, [buf]);
console.log('après :', buf.byteLength); // 0 → le buffer a bien été vidé (transféré)

try {
  const mod = await import('../pkg/imgproc_wasm.js');
  await mod.default();

  runtime.apply_filter = mod.apply_filter;

  if (typeof runtime.apply_filter !== 'function') {
    throw new Error("export 'apply_filter' absent du module");
  }
} catch (e) {
  console.error(e);

  dom.imageError.textContent =
    'Échec du chargement WebAssembly — recharge la page ou consulte la console.';
  dom.imageError.hidden = false;

  report_module_failure(e);
  throw e;
}

setup_compare();
setup_filters();
setup_loader();
setup_benchmark();
setup_export();

run_tests();
