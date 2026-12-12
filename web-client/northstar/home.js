const byId = id => document.getElementById(id);
const sections = new Map([
  ['play', ['Minnesota']],
  ['pokedex', ['Northwoods Pokédex', '/pokedex/']],
  ['sounds', ['Sound Explorer', '/northstar/sounds/']],
  ['atlas', ['World atlas', '/northstar/atlas/']],
  ['studio', ['Model studio', '/northstar/studio/']],
]);
const frames = new Map();
const landscapes = [
  ['Grand Marais', 'Northern lights', '3.webp'],
  ['Winona', 'Station square', '1.webp'],
  ['Duluth', 'Aerial lift bridge', '2.webp'],
  ['Grand Marais', 'Breakwater light', '0.webp'],
];
let slide = 0;
function turn(delta) {
  slide = (slide + delta + landscapes.length) % landscapes.length;
  const [place, subtitle, source] = landscapes[slide];
  const image = byId('land').cloneNode();
  image.src = '/northstar/' + source;
  byId('land').replaceWith(image);
  byId('place').textContent = place;
  byId('subtitle').textContent = subtitle;
  byId('counter').firstChild.nodeValue = '0' + (slide + 1) + ' ';
}
byId('prev').onclick = () => turn(-1);
byId('next').onclick = () => turn(1);

function menus(id) {
  const options = id === 'options' && byId('modes').hidden;
  const nav = id === 'open-menu' && !byId('links').classList.contains('show');
  byId('options').setAttribute('aria-expanded', options);
  byId('modes').hidden = !options;
  byId('open-menu').setAttribute('aria-expanded', nav);
  byId('links').classList.toggle('show', nav);
}
document.addEventListener('click', event => menus(event.target.closest('button')?.id));
document.addEventListener('keydown', event => {
  if (document.querySelector('dialog[open]')) return;
  if (event.key === 'Escape') {
    document.querySelector('[aria-expanded=true]')?.focus();
    menus();
  }
  if (byId('home').hidden) return;
  if (event.key === 'ArrowLeft') turn(-1);
  if (event.key === 'ArrowRight') turn(1);
});
window.addEventListener('blur', () => menus());
const video = document.querySelector('video');
byId('help').onclick = () => byId('controls').showModal();
byId('trailer').onclick = () => {
  byId('movie').showModal();
  if (!video.src) video.src = '/northstar/minnesota.mp4';
  video.play().catch(() => {});
};
byId('movie').onclose = () => video.pause();

// Old player bookmarks used the root query string and save links used a
// fragment. Hand them to the same frame once, then keep secrets out of links.
function initialPlayer() {
  const params = new URLSearchParams(location.search);
  const save = location.hash.startsWith('#geothite-save=');
  const direct = ['view', 'multiplayer', 'multiplayer_server', 'player_id', 'token',
    'preview', 'renderer', 'flygon'].some(key => params.has(key));
  if (!save && !direct) return;
  const url = '/player.html' + location.search + (save ? location.hash : '');
  history.replaceState(null, '', '/#play');
  return url;
}
const playerLink = initialPlayer();

function gameUrl(choice, mode) {
  if (playerLink) return playerLink;
  const multiplayer = choice === 'multiplayer';
  const view = multiplayer ? mode : choice;
  const renderer = ['2d', 'tui'].includes(view) ? view : '3d';
  return '/player.html?view=' + renderer + (multiplayer ? '' : '&multiplayer=off');
}

// Both return links and a subsequent refresh must keep the live save slot
// and renderer, including changes made by the player's own view controls.
function rememberGame(frame) {
  const url = new URL(frame.src);
  const multiplayer = url.searchParams.get('multiplayer') !== 'off';
  const requested = frame.contentDocument?.body?.dataset.view || url.searchParams.get('view');
  const view = ['2d', 'tui'].includes(requested) ? requested : '3d';
  const hash = '#play' + (multiplayer ? '/multiplayer' : '') + (view === '3d' ? '' : '/' + view);
  byId('play').hash = hash;
  document.querySelector('nav [data-section=play]').hash = hash;
  if (!frame.hidden && location.hash !== hash) history.replaceState(null, '', hash);
}

// Keep a single owner of the game's Web Lock, canvas and save slot. Only
// change visibility. Navigating the frame or reparenting it destroys WASM.
function activate(frame, visible) {
  frame.hidden = !visible;
  frame.inert = !visible;
  const doc = frame.contentDocument;
  if (!doc) return;
  doc.dispatchEvent(new Event('northstar-visibility'));
  if (!visible) {
    doc.querySelectorAll('audio, video').forEach(media => media.pause());
  } else if (frame.dataset.section === 'play' && !doc.querySelector('dialog[open], #player-options[open]')) {
    doc.querySelector('#crystal-canvas')?.focus({ preventScroll: true });
  }
}

function attach(frame) {
  const doc = frame.contentDocument;
  if (!doc) return;
  const section = frame.dataset.section;
  const sheet = doc.createElement('link');
  sheet.rel = 'stylesheet';
  sheet.href = '/northstar/companion.css';
  doc.documentElement.dataset.companion = section;
  doc.head.append(sheet);
  if (!frame.hidden) byId('status').hidden = true;
  doc.addEventListener('pointerdown', () => menus(), true);
  if (section === 'play') {
    rememberGame(frame);
    new MutationObserver(() => rememberGame(frame)).observe(doc.body, { attributeFilter: ['data-view'] });
    const link = doc.querySelector('.guide-link');
    if (link) {
      link.textContent = 'Northwoods Pokédex';
      link.href = new URL('#pokedex', location.href).href;
      link.target = '_parent';
      link.onclick = event => {
        event.preventDefault();
        link.closest('dialog')?.close();
        location.hash = 'pokedex';
      };
    }
  } else if (section === 'pokedex') {
    const media = doc.querySelector('.entry-hero .species-media');
    if (media && /^MN_\d+$/.test(doc.body.dataset.species)) {
      const link = doc.createElement('a');
      link.className = 'explore-cry';
      link.textContent = 'Open in Sound Explorer →';
      link.target = '_parent';
      link.href = new URL('#sounds/CRY_' + doc.body.dataset.species, location.href).href;
      media.after(link);
    }
  }
  activate(frame, !frame.hidden);
}

function openSection(section, choice, mode, dexEffects) {
  let frame = frames.get(section);
  const [title, url] = sections.get(section);
  const loaded = !!frame;
  if (!frame) frame = document.createElement('iframe');
  if (section === 'sounds') {
    frame.toggleAttribute('data-dex-effects', dexEffects);
    frame.dataset.move = dexEffects && /^[A-Z0-9_]+$/.test(mode) ? mode : '';
    frame.dataset.sound = /^(routes|effects|[A-Z0-9_]+)$/.test(choice) ? choice : '';
  }
  if (loaded) {
    activate(frame, true);
    if (section === 'play') rememberGame(frame);
    return;
  }
  frame.title = title;
  frame.dataset.section = section;
  frame.allow = 'fullscreen; gamepad';
  frame.addEventListener('load', () => attach(frame));
  frame.src = section === 'play' ? gameUrl(choice, mode) : url;
  frames.set(section, frame);
  byId('status').textContent = 'Opening ' + title + '…';
  byId('status').hidden = false;
  byId('content').append(frame);
  if (section === 'play') {
    rememberGame(frame);
    byId('play').querySelector('span').textContent = 'Continue';
    byId('options').hidden = true;
    document.querySelector('nav [data-section=play] span').textContent = 'Game';
    document.querySelector('nav [data-section=play]').setAttribute('aria-label', 'Return to game');
  }
}

function navigate() {
  const [requested, choice, mode] = location.hash.slice(1).split('/');
  const section = sections.has(requested) ? requested : 'home';
  // Keep the current guide page and use the same player as the Sounds tab.
  const dexEffects = section === 'pokedex' && choice === 'effects';
  const view = dexEffects ? 'sounds' : section;
  menus();
  document.querySelector('dialog[open]')?.close();
  document.body.dataset.section = section;
  byId('home').hidden = section !== 'home';
  byId('status').hidden = true;
  for (const link of document.querySelectorAll('header a')) {
    if ((link.dataset.section || link.hash.slice(1)) === section) link.setAttribute('aria-current', 'page');
    else link.removeAttribute('aria-current');
  }
  document.title = 'Northstar · ' + (dexEffects ? 'Pokédex sound effects' : sections.get(section)?.[0] || 'Minnesota');
  for (const [name, frame] of frames) {
    if (name !== view && !frame.hidden) activate(frame, false);
  }
  if (section === 'home') {
    if (!byId('land').src) turn(0);
  } else {
    openSection(view, choice, mode, dexEffects);
  }
}
if (playerLink && window !== window.top) {
  // Existing embeds such as Flygon still point at the old game URL.
  location.replace(playerLink);
} else {
  window.addEventListener('hashchange', navigate);
  navigate();
}
