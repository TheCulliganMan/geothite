const byId = id => document.getElementById(id);
const gameName = document.title;
const sections = new Map([
  ['play', [gameName]],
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
const previews = landscapes.map(([place, subtitle, source], index) => {
  const button = document.createElement('button');
  button.title = place + ' · ' + subtitle;
  button.setAttribute('aria-label', button.title);
  button.style.setProperty('--preview', 'url(/northstar/' + source + ')');
  button.onclick = () => {
    if (slide !== index) showLandscape(index);
  };
  byId('previews').append(button);
  return button;
});
let slide = 0;
function showLandscape(index) {
  slide = (index + landscapes.length) % landscapes.length;
  const [place, subtitle, source] = landscapes[slide];
  byId('unavailable').hidden = true;
  byId('land').src = '/northstar/' + source;
  byId('place').textContent = place;
  byId('subtitle').textContent = subtitle;
  byId('counter').textContent = (slide + 1) + ' / ' + landscapes.length;
  previews.forEach((button, i) => button.setAttribute('aria-pressed', i === slide));
}
byId('land').onerror = () => { byId('unavailable').hidden = false; };
byId('gallery').onclick = () => {
  showLandscape(slide);
  byId('postcards').showModal();
};
byId('prev').onclick = () => showLandscape(slide - 1);
byId('next').onclick = () => showLandscape(slide + 1);

function menus(id) {
  const options = id === 'options' && byId('modes').hidden;
  const nav = id === 'open-menu' && !byId('links').classList.contains('show');
  byId('options').setAttribute('aria-expanded', options);
  byId('modes').hidden = !options;
  byId('open-menu').setAttribute('aria-expanded', nav);
  byId('links').classList.toggle('show', nav);
}
document.addEventListener('click', event => {
  if (event.target.closest('#links a[download]')) byId('open-menu').focus();
  menus(event.target.closest('button')?.id);
});
document.addEventListener('focusin', event => {
  if (byId('links').classList.contains('show') && !event.target.closest('#links, #open-menu')) menus();
});
document.addEventListener('keydown', event => {
  if (!byId('postcards').open) {
    if (event.key === 'Escape' && !document.querySelector('dialog[open]')) {
      document.querySelector('[aria-expanded=true]')?.focus();
      menus();
    }
    return;
  }
  if (event.altKey || event.ctrlKey || event.metaKey) return;
  if (event.key !== 'ArrowLeft' && event.key !== 'ArrowRight') return;
  showLandscape(slide + (event.key === 'ArrowRight' ? 1 : -1));
  if (previews.includes(event.target)) previews[slide].focus({ preventScroll: true });
});
window.addEventListener('blur', () => menus());
const video = document.querySelector('video');
byId('help').onclick = () => byId('controls').showModal();
video.onerror = () => {
  video.hidden = true;
  byId('movie-error').hidden = false;
};
byId('trailer').onclick = () => {
  byId('movie').showModal();
  if (!video.src || video.error) {
    byId('movie-error').hidden = true;
    video.hidden = false;
    video.src = '/northstar/minnesota.mp4';
  }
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
  if (document.documentElement.hasAttribute('data-pixels-only')) {
    const url = new URL(playerLink || '/player.html', location.href);
    if (!playerLink && choice !== 'multiplayer') url.searchParams.set('multiplayer', 'off');
    url.searchParams.set('view', '2d');
    return url.pathname + url.search + url.hash;
  }
  if (playerLink) return playerLink;
  const multiplayer = choice === 'multiplayer';
  const view = multiplayer ? mode : choice;
  // Plain Play lets the player restore its saved view or use the pack default.
  const url = new URL('/player.html', location.href);
  if (['2d', '3d', 'tui'].includes(view)) url.searchParams.set('view', view);
  if (!multiplayer) url.searchParams.set('multiplayer', 'off');
  return url.pathname + url.search;
}

// Both return links and a subsequent refresh must keep the live save slot
// and renderer, including changes made by the player's own view controls.
function rememberGame(frame) {
  const url = new URL(frame.src);
  const multiplayer = url.searchParams.get('multiplayer') !== 'off';
  // In-place switches update the player URL without changing the iframe src.
  const view = new URLSearchParams(frame.contentWindow?.location.search).get('view') ?? url.searchParams.get('view');
  const hash = '#play' + (multiplayer ? '/multiplayer' : '') + (['2d', '3d', 'tui'].includes(view) ? '/' + view : '');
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
  const title = dexEffects ? 'Pokédex sound effects' : sections.get(section)?.[0];
  document.title = title && title !== gameName ? gameName + ' · ' + title : gameName;
  for (const [name, frame] of frames) {
    if (name !== view && !frame.hidden) activate(frame, false);
  }
  if (section !== 'home') openSection(view, choice, mode, dexEffects);
}
if (playerLink && window !== window.top) {
  // Existing embeds such as Flygon still point at the old game URL.
  location.replace(playerLink);
} else {
  window.addEventListener('hashchange', navigate);
  navigate();
}
