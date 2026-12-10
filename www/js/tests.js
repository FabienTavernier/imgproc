import { apply_sobel_js, buffers_equal } from './benchmark.js';
import { runtime } from './state.js';

const TEST_IDS = ['test-1', 'test-2', 'test-3', 'test-4', 'test-5', 'test-6'];

function report(id, ok, detail) {
  const el = document.getElementById(id);
  el.classList.add(ok ? 'pass' : 'fail');
  el.querySelector('code').textContent = detail;
}

function bytes_equal(actual, expected) {
  const a = Array.from(actual);
  return a.length === expected.length && a.every((v, i) => v === expected[i]);
}

const RED_2PX = new Uint8Array([255, 0, 0, 255, 255, 0, 0, 255]);

export function run_tests() {
  // Test 1 — invert
  try {
    const out = runtime.apply_filters(
      'invert',
      new Float64Array([0]),
      RED_2PX,
      2,
      1,
    );
    const ok = bytes_equal(out.slice(0, 4), [0, 255, 255, 255]);
    report('test-1', ok, `Uint8Array [${out.join(', ')}]`);
  } catch (e) {
    report('test-1', false, String(e));
  }

  // Test 2 — buffer de mauvaise taille : message explicite, pas de panic
  // (le message est vérifié : une erreur quelconque ne doit PAS faire passer le test)
  try {
    runtime.apply_filters(
      'invert',
      new Float64Array([0]),
      new Uint8Array([1, 2, 3]),
      2,
      1,
    );
    report('test-2', false, 'aucune erreur levée (inattendu)');
  } catch (e) {
    const msg = String(e);
    report('test-2', msg.includes('octets'), msg);
  }

  // Test 3 — filtre inconnu : rejet par le catalogue du core
  try {
    runtime.apply_filters('zoom', new Float64Array([0]), RED_2PX, 2, 1);
    report('test-3', false, 'aucune erreur levée (inattendu)');
  } catch (e) {
    const msg = String(e);
    report('test-3', msg.includes('filtre inconnu'), msg);
  }

  // Test 4 — sobel : deux pixels identiques → gradient nul → noir, alpha préservé
  try {
    const out = runtime.apply_filters(
      'sobel',
      new Float64Array([40]),
      RED_2PX,
      2,
      1,
    );
    const ok = bytes_equal(out, [0, 0, 0, 255, 0, 0, 0, 255]);
    report('test-4', ok, `Uint8Array [${out.join(', ')}]`);
  } catch (e) {
    report('test-4', false, String(e));
  }

  // Test 5 — la version JavaScript du benchmark doit produire les mêmes pixels que WASM
  try {
    const sample = new Uint8Array([
      0, 0, 0, 255, 30, 70, 100, 255, 200, 100, 50, 128, 20, 40, 60, 255, 100,
      130, 200, 255, 255, 255, 255, 255, 0, 255, 0, 255, 50, 20, 10, 255, 123,
      45, 67, 255,
    ]);
    const rust = runtime.apply_filters(
      'sobel',
      new Float64Array([40]),
      sample,
      3,
      3,
    );
    const js = apply_sobel_js(sample, 3, 3, 40);
    report('test-5', buffers_equal(rust, js), 'Sobel JavaScript / WASM');
  } catch (e) {
    report('test-5', false, String(e));
  }

  // Test 6 — une chaîne est appliquée dans l'ordre et accepte une chaîne vide
  try {
    const sample = new Uint8Array([
      0, 0, 0, 255, 40, 40, 40, 255, 100, 100, 100, 255, 30, 30, 30, 255, 220,
      220, 220, 255, 10, 10, 10, 255, 180, 180, 180, 255, 70, 70, 70, 255, 250,
      250, 250, 255,
    ]);
    const chain = runtime.apply_filters(
      'pixelate,sobel',
      new Float64Array([2, 0]),
      sample,
      3,
      3,
    );
    const reverse = runtime.apply_filters(
      'sobel,pixelate',
      new Float64Array([0, 2]),
      sample,
      3,
      3,
    );
    const unchanged = runtime.apply_filters(
      '',
      new Float64Array(),
      sample,
      3,
      3,
    );
    report(
      'test-6',
      !buffers_equal(chain, reverse) && buffers_equal(unchanged, sample),
      'ordre des filtres et chaîne vide',
    );
  } catch (e) {
    report('test-6', false, String(e));
  }
}

export function report_module_failure(error) {
  for (const id of TEST_IDS) {
    report(id, false, `module wasm non chargé — ${error}`);
  }
}
