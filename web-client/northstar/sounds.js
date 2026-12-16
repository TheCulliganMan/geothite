// Run alongside the Explorer player. Use its selection and stop
// handlers so that a pending decode or a queued evolution line also stops.
const backToDex = document.createElement('button');
backToDex.className = 'back-to-dex';
backToDex.textContent = '← Pokédex';
backToDex.setAttribute('aria-label', 'Back to Pokédex');
backToDex.hidden = true;
backToDex.onclick = () => {
  if (window.frameElement.hasAttribute('data-from-guide')) window.parent.history.back();
  else window.parent.location.hash = 'pokedex';
};
document.querySelector('header h1').before(backToDex);
document.addEventListener('keydown', event => {
  if (event.key === 'Escape' && !backToDex.hidden && !document.querySelector('dialog[open]')) {
    event.preventDefault();
    backToDex.click();
  }
}, true);
document.addEventListener('northstar-visibility', () => {
  const frame = window.frameElement;
  if (!frame) return;
  if (frame.hidden) {
    stop();
    return;
  }
  backToDex.hidden = !frame.hasAttribute('data-dex-effects');
  const target = frame.dataset.sound;
  if (!target) return;
  delete frame.dataset.sound;
  document.querySelector('dialog[open]')?.close();
  if (target === 'routes') collection('music', 'MN · Routes');
  else if (target === 'games') collection('music', 'MN · Minigames & Casino');
  else if (target === 'effects' && document.querySelector('[data-tab=effects]')) {
    collection('effects');
    const move = frame.dataset.move;
    if (move) {
      const name = effects.flatMap(t => t.locations).find(label => label.toUpperCase().replace(/[^A-Z0-9]+/g, '_') === move);
      if (name) {
        $('search').value = name;
        list();
        select(shown[0], false);
      }
    }
    if (!backToDex.hidden) backToDex.focus({ preventScroll: true });
  } else {
    const track = catalog.find(item => item.id === target);
    if (!track) return;
    collection(track.number ? 'cries' : track.kind === 'sound_effect' ? 'effects' : 'music');
    select(track, false);
  }
  window.scrollTo(0, 0);
});
