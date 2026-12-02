import { runtime } from './state.js';

const worker = new Worker(new URL('../imgproc-worker.js', import.meta.url), {
  type: 'module',
});

let readyPromise = null;
let nextId = 0;

const pending = new Map(); // id → { resolve }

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
    console.error('worker (init) :', msg.message);
  }
}

worker.addEventListener('message', on_message);
worker.addEventListener('error', (e) =>
  console.error('worker error:', e.message),
);

function ensure_ready() {
  readyPromise ??= new Promise((resolve, reject) => {
    const listener = (event) => {
      if (event.data.type === 'ready') {
        resolve();
        worker.removeEventListener('message', listener);
      }

      if (event.data.type === 'error' && event.data.phase === 'init') {
        reject(new Error(event.data.message));
      }
    };

    worker.addEventListener('message', listener);
    worker.postMessage({ type: 'init' });
  });

  return readyPromise;
}

export async function compute_in_worker(filter, data, width, height, param) {
  await ensure_ready();

  const id = ++nextId;

  return new Promise((resolve, reject) => {
    pending.set(id, { resolve, reject });
    worker.postMessage(
      { type: 'filter', id, filter, data, width, height, param },
      [data.buffer],
    );
  });
}
