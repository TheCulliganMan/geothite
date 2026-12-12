// Presentation only. Keep display preferences independent of profiles and saves.
const storageKey = 'geothite.display.v1';

export function mountDisplaySettings({ document, window }) {
  const root = document.documentElement;
  const controls = document.querySelector('#touch-controls');
  const dialog = document.querySelector('#display-dialog');
  const form = dialog.querySelector('form');
  const status = form.querySelector('[role=status]');
  const inputs = [...form.querySelectorAll('input')];
  const values = () => Object.fromEntries(inputs
    .filter(input => input.type === 'checkbox' || input.checked)
    .map(input => [input.name, input.type === 'checkbox' ? input.checked : input.value]));
  const defaults = values();
  const preview = () => {
    const { theme, size, pad, deck, previews, reminders } = values();
    root.dataset.theme = theme;
    root.dataset.pad = pad;
    root.dataset.buttonSize = size;
    root.classList.toggle('hide-previews', !previews);
    root.classList.toggle('hide-reminders', !reminders);
    // The disabled flag belongs to startup and also gates the physical controls.
    controls.toggleAttribute('hidden', deck === false);
  };
  const load = saved => {
    for (const input of inputs) input.checked = input.defaultChecked;
    for (const input of inputs) {
      const value = saved?.[input.name];
      if (input.type === 'checkbox' && typeof value === 'boolean') input.checked = value;
      if (input.type === 'radio' && value === input.value) input.checked = true;
    }
    preview();
  };
  let stored;
  try { stored = JSON.parse(window.localStorage.getItem(storageKey)); } catch {}
  load(stored);
  let selected = values();
  document.querySelector('#display').addEventListener('click', () => {
    document.querySelector('#player-options').open = false;
    status.textContent = '';
    dialog.showModal();
    dialog.scrollTop = 0;
  });
  form.addEventListener('change', preview);
  form.addEventListener('reset', event => { event.preventDefault(); load(defaults); });
  form.querySelector('[data-dismiss]').addEventListener('click', () => dialog.close());
  form.addEventListener('submit', event => {
    event.preventDefault();
    const next = values();
    try {
      window.localStorage.setItem(storageKey, JSON.stringify(next));
    } catch {
      if (!status.textContent) {
        status.textContent = 'Browser storage is unavailable. Choose Done again to apply until you reload.';
        status.scrollIntoView?.({ block: 'nearest' });
        return;
      }
    }
    selected = next;
    dialog.close();
  });
  dialog.addEventListener('close', () => load(selected));
  for (const type of ['keydown', 'keyup']) dialog.addEventListener(type, event => event.stopPropagation());
}
