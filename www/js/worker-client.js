// Protocole (voir ../imgproc-worker.js) :
//   → { type: 'init' }                ← { type: 'ready' } / { type: 'error', phase: 'init' }
//   → { type: 'filter', id, ... }     ← { type: 'result', id, data, width, height }
//                                       / { type: 'error', id, message }

let worker = null;
let dead = false;
let readyPromise = null;
let readyReject = null;
let nextId = 0;
const pending = new Map(); // id → { resolve, reject }

function on_message(event) {
  const msg = event.data;

  if (msg.type === 'result') {
    pending.get(msg.id)?.resolve(msg);
    pending.delete(msg.id);
    return;
  }

  if (msg.type === 'error' && msg.id != null) {
    pending.get(msg.id)?.reject(new Error(msg.message));
    pending.delete(msg.id);
    return;
  }

  if (msg.type === 'error') {
    // Erreur d'init signalée par le protocole : ensure_ready y répond
    // via son propre listener ; ici on journalise seulement.
    console.error('worker (init) :', msg.message);
  }
}

function fail_all(error) {
  dead = true;

  // Libère le worker cassé (module WASM + thread, s'il survivait).
  worker?.terminate();
  worker = null;

  if (readyReject) {
    readyReject(error);
    readyReject = null;
  }
  readyPromise = null;

  for (const { reject } of pending.values()) {
    reject(error);
  }
  pending.clear();
}

function get_worker() {
  if (worker) return worker;

  worker = new Worker(new URL('../imgproc-worker.js', import.meta.url), {
    type: 'module',
  });

  worker.addEventListener('message', on_message);
  worker.addEventListener('error', (event) => {
    const err =
      event.error ?? new Error(event.message ?? 'erreur worker fatale');
    console.error('worker error :', err);
    fail_all(err);
  });
  worker.addEventListener('messageerror', () => {
    const err = new Error('message du worker non désérialisable');
    console.error(err);
    fail_all(err);
  });

  return worker;
}

function ensure_ready() {
  if (dead) {
    throw new Error('worker définitivement indisponible');
  }

  if (readyPromise) {
    return readyPromise;
  }

  try {
    get_worker().postMessage({ type: 'init' });
  } catch (e) {
    fail_all(new Error(`worker non disponible : ${e}`));
    throw new Error(`worker non disponible : ${e}`);
  }

  readyPromise = new Promise((resolve, reject) => {
    readyReject = reject;

    const listener = (event) => {
      if (event.data.type === 'ready') {
        worker.removeEventListener('message', listener);
        readyReject = null;
        resolve();
      }
      if (event.data.type === 'error' && event.data.phase === 'init') {
        worker.removeEventListener('message', listener);
        fail_all(new Error(event.data.message));
      }
    };

    worker.addEventListener('message', listener);
  });

  return readyPromise;
}

export async function compute_in_worker(filter, data, width, height, param) {
  await ensure_ready();

  const id = ++nextId;

  return new Promise((resolve, reject) => {
    pending.set(id, { resolve, reject });

    try {
      worker.postMessage(
        { type: 'filter', id, filter, data, width, height, param },
        [data.buffer], // transfert : zéro copie à l'aller
      );
    } catch (error) {
      fail_all(error);
    }
  });
}
