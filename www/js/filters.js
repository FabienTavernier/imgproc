import { update_compare } from './compare.js';
import { ctx, dom } from './dom.js';
import { PARAM_RANGES, runtime, state } from './state.js';
import { compute_in_worker } from './worker-client.js';

let requestSeq = 0; // compteur d'ancienneté des requêtes
let lastApplied = 0; // id de la dernière requête réellement affichée
let workerBroken = false; // repli synchrone si le worker est indisponible
let nextFilterId = 0;

export function reset_slider(message = 'Paramètre (en fonction du filtre)') {
  dom.paramSlider.disabled = true;
  dom.paramSlider.value = 0;
  dom.paramSlider.style.setProperty('--range-progress', 0);

  dom.paramLabel.textContent = message;
  dom.paramOutput.textContent = '';

  update_compare(50);
}

function update_slider() {
  const min = Number(dom.paramSlider.min || 0);
  const max = Number(dom.paramSlider.max || 100);

  dom.paramSlider.style.setProperty(
    '--range-progress',
    (dom.paramSlider.value - min) / (max - min),
  );

  dom.paramOutput.textContent = dom.paramSlider.value;
}

function selected_step() {
  return state.filterChain.find((step) => step.id === state.selectedFilterId);
}

function configure_slider() {
  const step = selected_step();
  const range = step && PARAM_RANGES[step.filter];

  if (!range) {
    reset_slider('Pas de paramètre disponible');
    return;
  }

  dom.paramSlider.disabled = false;
  dom.paramSlider.min = range.min;
  dom.paramSlider.max = range.max;
  dom.paramSlider.value = step.param;

  if (dom.paramLabel) {
    dom.paramLabel.textContent = range.label;
  }

  if (dom.paramOutput) {
    dom.paramOutput.textContent = dom.paramSlider.value;
  }

  state.currentFilter = step.filter;
  update_slider();
}

function current_param() {
  const step = selected_step();
  return step && PARAM_RANGES[step.filter] ? Number(dom.paramSlider.value) : 0;
}

function filter_label(filter) {
  return (
    dom.controls
      .find((btn) => btn.dataset.filter === filter)
      ?.textContent.trim() ?? filter
  );
}

export function render_chain() {
  dom.filterChain.replaceChildren();

  state.filterChain.forEach((step, index) => {
    const node = dom.stepTemplate.content.cloneNode(true);
    const suffix = PARAM_RANGES[step.filter] ? ` : ${step.param}` : '';

    const item = node.querySelector('li');
    item.classList.toggle('is-disabled', !step.enabled);
    item.dataset.stepId = String(step.id);

    const select = node.querySelector('.filter-step-select');
    select.textContent = `${index + 1}. ${filter_label(step.filter)}${suffix}`;
    select.setAttribute(
      'aria-pressed',
      String(step.id === state.selectedFilterId),
    );

    const toggle = node.querySelector('.filter-step-toggle');
    toggle.textContent = step.enabled ? 'Désactiver' : 'Activer';
    toggle.setAttribute(
      'aria-label',
      `${toggle.textContent} ${filter_label(step.filter)}`,
    );

    const remove = node.querySelector('.filter-step-remove');
    remove.setAttribute('aria-label', `Supprimer ${filter_label(step.filter)}`);

    const up = node.querySelector('.filter-step-up');
    up.setAttribute('aria-label', `Monter ${filter_label(step.filter)}`);
    up.disabled = index === 0;

    const down = node.querySelector('.filter-step-down');
    down.setAttribute('aria-label', `Descendre ${filter_label(step.filter)}`);
    down.disabled = index === state.filterChain.length - 1;

    dom.filterChain.append(node);
  });

  dom.filterChainEmpty.hidden = state.filterChain.length > 0;
  dom.btnDownload.disabled = state.filterChain.length === 0;
}

function add_filter(filter) {
  const step = {
    id: ++nextFilterId,
    filter,
    param: PARAM_RANGES[filter]?.value ?? 0,
    enabled: true,
  };

  state.filterChain.push(step);
  state.selectedFilterId = step.id;
  state.currentFilter = step.filter;

  render_chain();
  configure_slider();
  dom.compare.classList.add('enabled');
  apply_current_filter();
}

function display_filtered(filtered, width, height) {
  ctx.putImageData(
    new ImageData(new Uint8ClampedArray(filtered), width, height),
    0,
    0,
  );
}

function apply_sync() {
  const filters = state.filterChain
    .filter((step) => step.enabled)
    .map((step) => ({ ...step }));

  const filtered = runtime.apply_filters(
    filters.map((step) => step.filter).join(','),
    new Float64Array(filters.map((step) => step.param)),
    new Uint8Array(state.originalData.data),
    dom.canvas.width,
    dom.canvas.height,
  );

  display_filtered(filtered, dom.canvas.width, dom.canvas.height);
}

export async function apply_current_filter() {
  if (!state.originalData) {
    return;
  }

  if (state.filterChain.length === 0) {
    requestSeq += 1;
    lastApplied = requestSeq;

    display_filtered(
      state.originalData.data,
      dom.canvas.width,
      dom.canvas.height,
    );

    dom.compare.classList.remove('enabled');
    dom.btnDownload.disabled = true;

    return;
  }

  if (workerBroken) {
    apply_sync();
    return;
  }

  const filters = state.filterChain
    .filter((step) => step.enabled)
    .map((step) => ({ ...step }));

  const id = ++requestSeq;
  const { width, height } = dom.canvas;

  try {
    const msg = await compute_in_worker(
      filters,
      new Uint8Array(state.originalData.data),
      width,
      height,
    );

    if (id <= lastApplied) {
      return; // une requête plus récente a déjà tranché
    }

    lastApplied = id;

    display_filtered(msg.data, msg.width, msg.height);
  } catch (e) {
    console.warn('Worker indisponible, repli synchrone :', e);
    workerBroken = true;
    apply_sync();
  }
}

export function setup_filters() {
  dom.controls.forEach((btn) => {
    btn.setAttribute(
      'aria-label',
      `Ajouter ${btn.textContent.trim()} à la chaîne`,
    );

    btn.addEventListener('click', () => {
      add_filter(btn.dataset.filter);
    });
  });

  dom.filterChain.addEventListener('click', (event) => {
    const action = event.target.closest('[data-action]');
    const item = action?.closest('[data-step-id]');

    if (!action || !item) {
      return;
    }

    const index = state.filterChain.findIndex(
      (step) => String(step.id) === item.dataset.stepId,
    );

    if (index < 0) {
      return;
    }

    const step = state.filterChain[index];

    switch (action.dataset.action) {
      case 'select':
        state.selectedFilterId = step.id;
        state.currentFilter = step.filter;

        configure_slider();
        render_chain();
        break;
      case 'toggle':
        step.enabled = !step.enabled;

        render_chain();
        apply_current_filter();
        break;
      case 'up':
        if (index > 0) {
          [state.filterChain[index - 1], state.filterChain[index]] = [
            state.filterChain[index],
            state.filterChain[index - 1],
          ];
          render_chain();
          apply_current_filter();
        }
        break;
      case 'down':
        if (index < state.filterChain.length - 1) {
          [state.filterChain[index + 1], state.filterChain[index]] = [
            state.filterChain[index],
            state.filterChain[index + 1],
          ];
          render_chain();
          apply_current_filter();
        }
        break;
      case 'remove':
        state.filterChain.splice(index, 1);

        if (step.id === state.selectedFilterId) {
          const next =
            state.filterChain[Math.min(index, state.filterChain.length - 1)];
          state.selectedFilterId = next?.id ?? null;
          state.currentFilter = next?.filter ?? null;

          configure_slider();
        }

        render_chain();
        apply_current_filter();
        break;
    }
  });

  dom.paramSlider.addEventListener('input', () => {
    update_slider();

    const step = selected_step();
    if (step) {
      step.param = current_param();
      render_chain();
    }

    apply_current_filter();
  });
}
