import { setup_benchmark } from './benchmark.js';
import { setup_compare } from './compare.js';
import { dom } from './dom.js';
import { setup_export } from './export.js';
import { setup_filters } from './filters.js';
import { setup_loader } from './loader.js';
import { runtime } from './state.js';
import { report_module_failure, run_tests } from './tests.js';
import { setup_webcam } from './webcam.js';

try {
  const mod = await import('../pkg/imgproc_wasm.js');
  await mod.default();

  runtime.apply_filters = mod.apply_filters;

  if (typeof runtime.apply_filters !== 'function') {
    throw new Error("export 'apply_filters' absent du module");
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
setup_webcam();

run_tests();

if ('serviceWorker' in navigator) {
  navigator.serviceWorker
    .register('./sw.js')
    .catch((error) =>
      console.error('Échec de l’enregistrement du service worker :', error),
    );
}
