const byId = id => document.getElementById(id);
const gameName = 'Northstar';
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
  if (event.target.closest('#links details')) return;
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

// The public shell accepts a mode, never a caller-supplied identity or host.
// Hand an incoming save to the frame in memory once. In particular the
// original fragment must not survive in iframe.src or shell history.
let incomingSave;
const pixelsOnly = document.documentElement.hasAttribute('data-pixels-only');
const publicPlayer = pixelsOnly || document.documentElement.hasAttribute('data-northstar-release');
function initialPlayer() {
  if (location.pathname !== '/') return;
  const params = new URLSearchParams(location.search);
  params.delete('flygon');
  const save = location.hash.startsWith('#geothite-save=');
  const direct = ['view', 'multiplayer', 'multiplayer_server', 'player_id', 'token',
    'preview', 'renderer'].some(key => params.has(key));
  if (!direct && !save && params.has('map') && (!location.hash || location.hash === '#maps')) {
    const route = new URLSearchParams();
    for (const key of ['map','region','chapter','guide','trainer','audit','time','actors','pins','x','y','z','place','weather','habitatX','habitatY','habitatMode','habitatTime','habitatStory','habitatSpecies','habitatMethod']) {
      if (params.has(key)) route.set(key,params.get(key));
    }
    history.replaceState(null, '', '/#maps?' + route);
    return;
  }
  if (publicPlayer) {
    if (save) incomingSave = location.hash.length <= 64000 ? location.hash : '#geothite-save=invalid';
    if (location.search || save) {
      let hash = save || (direct && !location.hash) ? '#play' : location.hash;
      // A direct view link is a display choice. Only the explicit multiplayer
      // route may select an online slot, even if the query contains an ID.
      if (!save && hash === '#play' && params.has('view')) {
        hash += !pixelsOnly && params.get('view') === '3d' ? '/3d' : '/2d';
      }
      history.replaceState(null, '', '/' + hash);
    }
    return;
  }
  if (!save && !direct) return;
  const url = '/player.html' + (params.size ? '?' + params : '') + (save ? location.hash : '');
  history.replaceState(null, '', '/#play');
  return url;
}
const privateEntry = Boolean(location.search) || location.hash.startsWith('#geothite-save=');
const playerLink = initialPlayer();
const pinned = document.documentElement.classList.contains('pinned');
if (pinned && location.pathname === '/' && !location.hash) {
  history.replaceState(history.state, '', location.pathname + location.search + '#play');
}

function gameUrl(choice, mode) {
  const multiplayer = choice === 'multiplayer';
  const view = multiplayer ? mode : choice;
  if (publicPlayer) {
    const base = '/player.html?multiplayer=' + (multiplayer ? 'on' : 'off');
    if (pixelsOnly || (view && view !== '3d')) return base + '&view=2d';
    return view === '3d' ? base + '&view=3d' : base;
  }
  if (playerLink) return playerLink;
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
  const view = new URLSearchParams(frame.contentDocument?.location.search).get('view') ?? url.searchParams.get('view');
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

// The guide is part of this document. Its generated pages carry only inert
// content until mounted. Keep the game's Web Lock and canvas alive across visits.
const guide = byId('pokedex');
const content = byId('content');
const guideLink = document.querySelector('nav [data-section=pokedex]');
const guidePath = /^\/pokedex\/(?:index\.html|moves\.html|state-fair\.html|species\/[a-z0-9_-]+\.html)?$/i;
const initialGuide = document.getElementById('guide-page');
const initialPath = location.pathname;
let lastGuide = '/pokedex/';
let activeGuide;
let game;
let explorer;
const guideVersion = new URL(document.currentScript.src).searchParams.get('v');
let worldGuide;
const worldHash = () => location.hash.startsWith("#maps?") ? location.hash.slice(6) : "";
const worldUrl = hash => "/#maps" + (hash ? "?" + hash : "");

function showWorldGuide() {
  const hash = new URLSearchParams(worldHash().replaceAll('&amp;', '&')).toString();
  if (hash !== worldHash()) history.replaceState(null, "", worldUrl(hash));
  if (worldGuide) {
    const changed = worldGuide.dataset.route !== hash;
    worldGuide.dataset.route = hash;
    activate(worldGuide, true);
    if (changed) worldGuide.dispatchEvent(new Event('northstar-open'));
    return;
  }
  const frame = document.createElement("iframe");
  frame.title = "World guide";
  frame.dataset.section = "maps";
  frame.dataset.route = hash;
  frame.addEventListener('northstar-link', event => {
    if (frame !== worldGuide || frame.hidden) return;
    const url = new URL(event.detail, location.href);
    if (url.origin === location.origin && (url.pathname === '/' || guidePath.test(url.pathname))) goTo(url.href);
  });
  frame.addEventListener('northstar-route', event => {
    if (frame !== worldGuide || frame.hidden || document.body.dataset.section !== 'maps') return;
    const {hash, push} = event.detail;
    if (typeof hash !== 'string' || hash.length >= 4096) return;
    frame.dataset.route = new URLSearchParams(hash).toString();
    const path = worldUrl(frame.dataset.route);
    if (path !== location.pathname + location.hash) history[push ? 'pushState' : 'replaceState'](null, '', path);
  });
  frame.addEventListener("load", () => attach(frame));
  frame.src = "/explorer/index.html?embedded=1" +
    (guideVersion ? '&v=' + encodeURIComponent(guideVersion) : '') + (hash ? "#" + hash : "");
  worldGuide = frame;
  byId("status").textContent = "Opening world guide…";
  byId("status").hidden = false;
  content.append(frame);
}

function showRetry(message) {
  const status = byId('status');
  const retry = document.createElement('button');
  retry.textContent = 'Try again';
  retry.onclick = navigate;
  status.replaceChildren(message + ' ', retry);
  status.hidden = false;
}

function loadScript(name, ready) {
  if (window[ready]) return Promise.resolve();
  return new Promise((resolve, reject) => {
    const script = document.createElement('script');
    script.src = '/pokedex/' + name + '.js?v=20261214-guide';
    script.onload = resolve;
    script.onerror = reject;
    document.head.append(script);
  });
}

function scrollGuide() {
  const id = location.hash.slice(1);
  const anchor = guide.shadowRoot?.getElementById(id);
  if (history.state?.guideScroll != null) content.scrollTop = history.state.guideScroll;
  else if (anchor && id !== 'guide') anchor.scrollIntoView({ block: 'start' });
  else content.scrollTop = 0;
}

async function showGuide() {
  const controller = new AbortController();
  const { signal } = controller;
  activeGuide = controller;
  const status = byId('status');
  status.textContent = 'Opening Northwoods Pokédex…';
  status.hidden = false;
  const path = location.pathname;
  const root = guide.shadowRoot ?? guide.attachShadow({ mode: 'open' });
  try {
    let page = initialPath === path ? initialGuide : null;
    if (!page) {
      const response = await fetch(path, { signal });
      if (!response.ok) throw new Error('Guide request failed: ' + response.status);
      const html = await response.text();
      if (signal.aborted) return;
      // Parse as inert markup, so no second home, scripts or media are started.
      const parsed = document.createElement('template');
      parsed.innerHTML = html;
      page = parsed.content.querySelector('#guide-page');
    }
    if (!page) throw new Error('Missing guide content');
    const fair = page.dataset.page === 'state-fair';
    const style = document.createElement('link');
    style.rel = 'stylesheet';
    style.href = '/pokedex/style.css?v=20261214-guide';
    const styled = new Promise((resolve, reject) => {
      style.onload = resolve;
      style.onerror = reject;
      signal.addEventListener('abort', resolve, { once: true });
    });
    root.append(style);
    await Promise.all([styled, fair ? loadScript('state-fair', 'mountStateFair') : loadScript('app', 'mountPokedex')]);
    if (signal.aborted) return;
    document.title = page.dataset.title;
    root.append(document.importNode(page.content, true));
    guide.hidden = false;
    status.hidden = true;
    if (fair) window.mountStateFair(root, signal);
    else window.mountPokedex(root, signal);
    if (root.querySelector('.dex-page[data-page=entry]') && !root.querySelector('.cut-notice')) {
      // The map belongs to this shell's Guide release, including when the
      // Pokédex was restaged from an older media export.
      const revision = guideVersion ? '?v=' + encodeURIComponent(guideVersion) : '';
      const maps = document.createElement('link');
      maps.rel = 'stylesheet';
      maps.href = '/explorer/dex-habitats.css' + revision;
      root.append(maps);
      import('/explorer/dex-habitats.js' + revision).then(module => {
        if (!signal.aborted) return module.mountDexHabitats(root, signal);
      }).catch(error => console.error('Could not open habitat maps', error));
    }
    const dialog = root.querySelector('#comparison');
    const syncDialog = () => content.classList.toggle('guide-dialog', !!dialog?.open);
    if (dialog) {
      const observer = new MutationObserver(syncDialog);
      observer.observe(dialog, { attributes: true, attributeFilter: ['open'] });
      signal.addEventListener('abort', () => observer.disconnect(), { once: true });
      syncDialog();
    }
    if (!root.activeElement) root.querySelector('.dex-page').focus({ preventScroll: true });
    scrollGuide();
  } catch (error) {
    if (signal.aborted) return;
    console.error(error);
    guide.hidden = true;
    showRetry('Could not open the Pokédex.');
  }
}

function leaveGuide() {
  if (!activeGuide) return;
  activeGuide.abort();
  activeGuide = null;
  content.classList.remove('guide-dialog');
  guide.hidden = true;
  guide.shadowRoot.replaceChildren();
}

function attach(frame) {
  if (!frame.isConnected) return;
  const doc = frame.contentDocument;
  const section = frame.dataset.section;
  // An iframe also fires load for an HTTP error page or a failed navigation.
  // Drop only the failed frame. A background failure must leave the active
  // page (and any running game in the other frame) alone.
  const marker = section === 'play' ? 'game-client' : section === 'maps' ? 'stage' : 'catalog';
  if (!doc || (publicPlayer && !doc.getElementById(marker))) {
    if (frame === game) game = null;
    if (frame === explorer) explorer = null;
    if (frame === worldGuide) worldGuide = null;
    frame.remove();
    if (!frame.hidden) showRetry('Could not open ' + frame.title + '.');
    return;
  }
  doc.documentElement.dataset.companion = section;
  if (!frame.hidden) byId('status').hidden = true;
  doc.addEventListener('pointerdown', () => menus(), true);
  if (section === 'play') {
    rememberGame(frame);
    byId('play').querySelector('span').textContent = 'Continue';
    byId('options').hidden = true;
    document.querySelector('nav [data-section=play] span').textContent = 'Game';
    document.querySelector('nav [data-section=play]').setAttribute('aria-label', 'Return to game');
    new MutationObserver(() => rememberGame(frame)).observe(doc.body, { attributeFilter: ['data-view'] });
    const link = doc.querySelector('.guide-link');
    if (link) {
      link.href = '/pokedex/';
      link.textContent = 'Northwoods Pokédex';
      link.target = '_parent';
      link.onclick = event => {
        event.preventDefault();
        link.closest('dialog')?.close();
        goTo(lastGuide);
      };
    }
  }
  activate(frame, !frame.hidden);
}

function openFrame(section, choice, mode, dexEffects) {
  let frame = section === 'play' ? game : explorer;
  const loaded = !!frame;
  if (!frame) frame = document.createElement('iframe');
  if (section === 'sounds') {
    frame.toggleAttribute('data-dex-effects', dexEffects);
    frame.toggleAttribute('data-from-guide', !!history.state?.fromGuide);
    frame.dataset.move = dexEffects && /^[A-Z0-9_]+$/.test(mode) ? mode : '';
    frame.dataset.sound = /^(routes|games|effects|[A-Z0-9_]+)$/.test(choice) ? choice : '';
  }
  if (loaded) {
    activate(frame, true);
    if (section === 'play') rememberGame(frame);
    return;
  }
  frame.title = section === 'play' ? gameName : 'Sound Explorer';
  frame.dataset.section = section;
  if (section === 'play') {
    frame.allow = 'fullscreen; gamepad';
    frame.toggleAttribute('data-pinned', pinned);
    if (incomingSave) {
      frame.northstarSave = incomingSave;
      incomingSave = undefined;
    }
  }
  frame.addEventListener('load', () => attach(frame));
  frame.src = section === 'play' ? gameUrl(choice, mode) : '/northstar/sounds/';
  byId('status').textContent = 'Opening ' + frame.title + '…';
  byId('status').hidden = false;
  content.append(frame);
  if (section === 'play') {
    game = frame;
    rememberGame(frame);
  } else explorer = frame;
}

function navigate() {
  if (location.pathname === '/' && location.hash.startsWith('#map=')) {
    history.replaceState(null, '', worldUrl(location.hash.slice(1)));
  }
  if (location.pathname === '/' && location.hash === '#pokedex') {
    history.replaceState(null, '', lastGuide);
  }
  const [requested, choice, mode] = location.hash.slice(1).split('?')[0].split('/');
  const dexEffects = location.pathname === '/' && requested === 'pokedex' && choice === 'effects';
  const section = guidePath.test(location.pathname) || dexEffects ? 'pokedex' :
    ['play', 'sounds', 'maps'].includes(requested) ? requested : 'home';
  const view = dexEffects ? 'sounds' : section;
  menus();
  document.querySelector('dialog[open]')?.close();
  leaveGuide();
  document.body.dataset.section = section;
  byId('home').hidden = section !== 'home';
  byId('status').hidden = true;
  content.scrollTop = 0;
  for (const link of document.querySelectorAll('header a')) {
    if ((link.dataset.section || link.hash.slice(1)) === section) link.setAttribute('aria-current', 'page');
    else link.removeAttribute('aria-current');
  }
  const title = dexEffects ? 'Pokédex sound effects' : { pokedex: 'Northwoods Pokédex', sounds: 'Sound Explorer', maps: 'World overview' }[section];
  document.title = title ? gameName + ' · ' + title : gameName;
  if (game && view !== 'play' && !game.hidden) activate(game, false);
  if (worldGuide && view !== 'maps' && !worldGuide.hidden) activate(worldGuide, false);
  if (explorer && view !== 'sounds') {
    activate(explorer, false);
    explorer.remove();
    explorer = null;
  }
  if (view === 'pokedex') {
    lastGuide = location.pathname + location.search + location.hash;
    showGuide();
  } else if (view === 'maps') showWorldGuide();
  else if (view !== 'home') openFrame(view, choice, mode, dexEffects);
}

function goTo(href) {
  const url = new URL(href, location.href);
  const fromGuide = !!activeGuide;
  if (fromGuide) {
    lastGuide = location.pathname + location.search + location.hash;
    history.replaceState({ ...history.state, guideScroll: content.scrollTop }, '', location.href);
  }
  const anchorOnly = fromGuide && url.pathname === location.pathname && url.search === location.search;
  if (url.href !== location.href) history.pushState({ fromGuide }, '', url);
  if (anchorOnly) scrollGuide();
  else navigate();
}

// Route normal in-site clicks without reloading the player. Browser gestures,
// downloads, new tabs and external sources retain native link behavior.
document.addEventListener('click', event => {
  if (event.defaultPrevented || event.button || event.ctrlKey || event.metaKey || event.altKey || event.shiftKey) return;
  const link = event.composedPath().find(node => node instanceof HTMLAnchorElement);
  if (!link || link.hasAttribute('download') || link.target === '_blank') return;
  const url = new URL(link.href);
  if (url.origin !== location.origin || !(url.pathname === '/' || guidePath.test(url.pathname))) return;
  event.preventDefault();
  goTo(link === guideLink && !activeGuide ? lastGuide : url.href);
});

for (const link of document.querySelectorAll('header a[href^="#"], #play')) {
  link.setAttribute('href', '/' + link.getAttribute('href'));
}
document.documentElement.setAttribute('data-northstar', '');
if ('scrollRestoration' in history) history.scrollRestoration = 'manual';
let popped;
window.addEventListener('popstate', () => {
  navigate();
  popped = location.href;
});
window.addEventListener('hashchange', () => {
  if (popped !== location.href) navigate();
  popped = null;
});
navigate();

// Keep the beacon out of embedded clients and incoming save/session links.
const siteToken = document.querySelector('meta[name="northstar-analytics"]')?.content;
if (siteToken && window === top && location.origin === 'https://geothite.ryanculligan.com'
    && !privateEntry
    && !document.querySelector('script[data-cf-beacon], script[src*="static.cloudflareinsights.com/"]')) {
  const beacon = document.createElement('script');
  beacon.src = 'https://static.cloudflareinsights.com/beacon.min.js';
  beacon.dataset.cfBeacon = JSON.stringify({ token: siteToken });
  beacon.referrerPolicy = 'no-referrer';
  document.head.append(beacon);
}
