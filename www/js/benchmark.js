import { dom } from './dom.js';
import { PARAM_RANGES, runtime, state } from './state.js';

export function apply_sobel_js(data, width, height, threshold) {
  const output = new Uint8Array(data.length);
  const luminances = new Float32Array(width * height);
  const f32 = Math.fround;

  for (let i = 0; i < luminances.length; i++) {
    const offset = i * 4;
    const red = f32(f32(0.2126) * data[offset]);
    const green = f32(f32(0.7152) * data[offset + 1]);
    const blue = f32(f32(0.0722) * data[offset + 2]);
    luminances[i] = f32(f32(red + green) + blue);
  }

  for (let y = 0; y < height; y++) {
    for (let x = 0; x < width; x++) {
      const offset = (y * width + x) * 4;
      const alpha = data[offset + 3];

      if (x === 0 || y === 0 || x === width - 1 || y === height - 1) {
        output[offset + 3] = alpha;
        continue;
      }

      const top = (y - 1) * width;
      const middle = y * width;
      const bottom = (y + 1) * width;
      const tl = luminances[top + x - 1];
      const tm = luminances[top + x];
      const tr = luminances[top + x + 1];
      const ml = luminances[middle + x - 1];
      const mr = luminances[middle + x + 1];
      const bl = luminances[bottom + x - 1];
      const bm = luminances[bottom + x];
      const br = luminances[bottom + x + 1];

      let gx = f32(-tl - f32(2 * ml));
      gx = f32(gx - bl);
      gx = f32(gx + tr);
      gx = f32(gx + f32(2 * mr));
      gx = f32(gx + br);

      let gy = f32(-tl - f32(2 * tm));
      gy = f32(gy - tr);
      gy = f32(gy + bl);
      gy = f32(gy + f32(2 * bm));
      gy = f32(gy + br);

      const squaredMagnitude = f32(f32(gx * gx) + f32(gy * gy));
      const magnitude = f32(Math.sqrt(squaredMagnitude));
      const value =
        threshold > 0 && magnitude < threshold
          ? 0
          : Math.floor(Math.min(magnitude, 255) + 0.5);

      output[offset] = value;
      output[offset + 1] = value;
      output[offset + 2] = value;
      output[offset + 3] = alpha;
    }
  }

  return output;
}

export function buffers_equal(left, right) {
  if (left.length !== right.length) return false;
  for (let i = 0; i < left.length; i++) {
    if (left[i] !== right[i]) return false;
  }
  return true;
}

function median(values) {
  const sorted = [...values].sort((a, b) => a - b);
  return sorted[Math.floor(sorted.length / 2)];
}

function next_frame() {
  return new Promise((resolve) => requestAnimationFrame(resolve));
}

async function run_sobel_benchmark() {
  if (!state.originalData) {
    return;
  }

  dom.benchmarkButton.disabled = true;
  dom.benchmarkRustOutput.textContent = '…';
  dom.benchmarkJsOutput.textContent = '…';

  const threshold =
    state.currentFilter === 'sobel'
      ? Number(dom.paramSlider.value)
      : PARAM_RANGES.sobel.value;
  dom.benchmarkStatus.textContent = `Échauffement puis 5 mesures (${dom.canvas.width}×${dom.canvas.height}, seuil ${threshold})…`;
  await next_frame();

  try {
    const run_rust = () =>
      runtime.apply_filters(
        'sobel',
        new Float64Array([threshold]),
        state.originalData.data,
        dom.canvas.width,
        dom.canvas.height,
      );
    const run_js = () =>
      apply_sobel_js(
        state.originalData.data,
        dom.canvas.width,
        dom.canvas.height,
        threshold,
      );

    run_rust();
    run_js();
    await next_frame();

    const rustTimes = [];
    const jsTimes = [];
    let rustOutput;
    let jsOutput;

    for (let i = 0; i < 5; i++) {
      const first = i % 2 === 0 ? run_rust : run_js;
      const second = i % 2 === 0 ? run_js : run_rust;

      let start = performance.now();
      const firstOutput = first();
      const firstDuration = performance.now() - start;

      start = performance.now();
      const secondOutput = second();
      const secondDuration = performance.now() - start;

      if (i % 2 === 0) {
        rustOutput = firstOutput;
        rustTimes.push(firstDuration);
        jsOutput = secondOutput;
        jsTimes.push(secondDuration);
      } else {
        jsOutput = firstOutput;
        jsTimes.push(firstDuration);
        rustOutput = secondOutput;
        rustTimes.push(secondDuration);
      }

      await next_frame();
    }

    dom.benchmarkRustOutput.textContent = `${median(rustTimes).toFixed(2)} ms`;
    dom.benchmarkJsOutput.textContent = `${median(jsTimes).toFixed(2)} ms`;
    dom.benchmarkStatus.textContent = buffers_equal(rustOutput, jsOutput)
      ? 'Sorties identiques · médiane de 5 mesures après échauffement.'
      : "Attention : les sorties diffèrent, la comparaison des temps n'est pas équivalente.";
  } catch (error) {
    console.error('Échec du benchmark Sobel :', error);
    dom.benchmarkRustOutput.textContent = '—';
    dom.benchmarkJsOutput.textContent = '—';
    dom.benchmarkStatus.textContent =
      'Le benchmark a échoué. Consulte la console pour plus de détails.';
  } finally {
    dom.benchmarkButton.disabled = !state.originalData;
  }
}

export function reset_benchmark_ui() {
  dom.benchmarkButton.disabled = false;
  dom.benchmarkRustOutput.textContent = '—';
  dom.benchmarkJsOutput.textContent = '—';
  dom.benchmarkStatus.textContent =
    'Image chargée. Lance le benchmark pour mesurer Sobel.';
}

export function setup_benchmark() {
  dom.benchmarkButton.addEventListener('click', run_sobel_benchmark);
}
