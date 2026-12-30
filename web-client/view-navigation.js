// Three presentation modes, one Rust engine and one input/save session.
import { modeKey, savedRendererView } from './view-preference.js';

const bindings = new WeakMap();
export function preferredRendererView(location, storage, legacyEnabled = false, allow3D = true, northstar = false) {
  const requested = new URLSearchParams(location.search).get('view');
  if (['2d','3d','tui'].includes(requested)) return requested === '3d' && !allow3D ? '2d' : requested;
  if (location.pathname.startsWith('/tui')) return 'tui';
  const mode = savedRendererView(storage, northstar) ?? (northstar || legacyEnabled ? '3d' : '2d');
  return mode === '3d' && !allow3D ? '2d' : mode;
}
export function mountViewNavigation({ document, location, history, setMode, currentMode, allow3D = true }) {
  const nav = document.querySelector('#view-navigation');
  const existing = bindings.get(nav);
  if (existing) {
    existing.setMode = setMode; existing.currentMode = currentMode; existing.allow3D = allow3D;
    existing.sync(); return existing.sync;
  }
  const binding = { setMode, currentMode, allow3D };
  const sync = () => {
    for (const link of nav.querySelectorAll('[data-view]')) {
      link.hidden = link.dataset.view === '3d' && !binding.allow3D;
      if (!link.hidden && link.dataset.view === binding.currentMode()) link.setAttribute('aria-current','page');
      else link.removeAttribute('aria-current');
    }
  };
  binding.sync = sync; bindings.set(nav,binding);
  nav.addEventListener('click', event => {
    const link = event.target.closest('[data-view]');
    if (!link) return;
    if (link.dataset.view === '3d' && !binding.allow3D) { event.preventDefault(); return; }
    if (event.ctrlKey || event.metaKey || event.shiftKey || event.altKey) return;
    event.preventDefault();
    // A first 3D download may need a checkpoint. Keep the current URL and
    // selected tab until the player has actually accepted the switch.
    if (binding.setMode(link.dataset.view) === false) return;
    const url = new URL(location.href); url.searchParams.set('view',link.dataset.view);
    history.replaceState(null,'',url); sync();
  });
  sync(); return sync;
}

export function mountRendererViews(wasm, viewControls, {
  document, window, canvas, startIn3D = false, load3D, explicitView,
}) {
  const {location,history,localStorage:storage}=window;
  if (document.documentElement?.hasAttribute('data-pixels-only')) {
    const url = new URL(location.href);
    url.searchParams.set('view', '2d');
    history.replaceState(null, '', url);
    document.body.dataset.view = '2d';
    for (const control of document.querySelectorAll('[data-voxel-controls]')) control.hidden = true;
    wasm.crystal_configure_text_view(false, 80, 40, true);
    return;
  }
  const allow3D = !load3D && wasm.crystal_voxel_view_allowed?.() !== false;
  const release = document.documentElement.hasAttribute('data-northstar-release');
  const northstar = release || (allow3D && wasm.crystal_voxel_view_default?.() === true);
  for (const control of document.querySelectorAll('[data-voxel-controls]')) control.hidden = !allow3D && !load3D;
  if(document.documentElement.classList.contains('flygon-embedded')) {
    wasm.crystal_configure_text_view(false,80,40,true);
    return;
  }
  const surface=document.querySelector('#tui-surface');
  const terminal=document.querySelector('#tui-screen');
  const output=document.querySelector('#tui-canvas');
  const styleButton=document.querySelector('#tui-style-toggle');
  const legacyToggle=document.querySelector('#view-toggle');
  const resetCamera=document.querySelector('#reset-camera');
  let mode='2d', painted=!release && storage.getItem('geothite.tui.view')!=='text';
  let painter, dispose, timer, previousHtml, previousDetail, currentColumns, currentRows;
  let sync=()=>{};
  const configure=()=>{
    const coarse=window.matchMedia('(pointer: coarse)').matches;
    const bounds=surface.getBoundingClientRect?.();
    const width=bounds?.width||window.innerWidth;
    const height=Math.max(180,bounds?.height||(window.innerHeight-72-(coarse?180:0)));
    const cell=Math.min(11,width/40,height/52);
    currentColumns=Math.max(40,Math.min(128,Math.floor(width/cell)));
    currentRows=Math.max(26,Math.min(70,Math.floor(height/(cell*2))));
    surface.style.setProperty('--tui-width',`${currentColumns*cell}px`);
    wasm.crystal_configure_text_view(mode==='tui'&&!document.hidden,currentColumns,currentRows,painted);
  };
  const sample=()=>{
    clearTimeout(timer);
    if(mode!=='tui'||document.hidden)return;
    const raw=wasm.crystal_text_view_frame();
    if(raw&&painter){
      const frame=JSON.parse(raw);
      if(frame.error){terminal.textContent=frame.error;terminal.style.opacity='1';output.hidden=true;}
      else {
        output.hidden=false;terminal.style.opacity='';
        if(frame.html!==previousHtml||frame.detail?.html!==previousDetail){
          terminal.innerHTML=frame.html;
          dispose?.();dispose=painter(output,terminal,frame.detail??undefined);
          previousHtml=frame.html;previousDetail=frame.detail?.html;
        } else if(frame.detail?.sizes) dispose?.updateDots(frame.detail.sizes);
        // Read-only evidence from the renderer's real controller snapshot.
        surface.dataset.frame=String(frame.frame);
      }
    }
    timer=window.setTimeout(sample,100);
  };
  const setMode=(value, remember = true)=>{
    if(!['2d','3d','tui'].includes(value) || (release && value === 'tui')) return false;
    if (value === '3d' && !allow3D && load3D) {
      load3D();
      return false;
    }
    if(value==='3d'&&!allow3D)value='2d';
    mode=value;
    if (allow3D) viewControls.setEnabled(mode==='3d');
    document.body.dataset.view=mode;
    if (resetCamera) resetCamera.hidden = mode !== '3d';
    if (remember || !northstar) storage.setItem(modeKey(northstar),mode);
    sync();
    if (!document.querySelector('dialog[open]')) canvas.focus({preventScroll:true});
    if (release) return;
    surface.hidden=mode!=='tui';styleButton.hidden=mode!=='tui';
    styleButton.textContent=painted?'Text':'Paint';
    styleButton.setAttribute('aria-label',painted?'Switch TUI to text':'Switch TUI to painted');
    canvas.setAttribute('aria-hidden',String(mode==='tui'));
    configure();
    clearTimeout(timer);
    if(mode==='tui'){
      import('./tui/ascii-frame.js').then(module=>{painter=module.paintTerminal;sample();});
    } else {dispose?.();dispose=undefined;previousHtml=previousDetail=undefined;}
  };
  sync=mountViewNavigation({document,location,history,setMode,currentMode:()=>mode,allow3D:allow3D || Boolean(load3D)});
  document.querySelector('#view-navigation').hidden = false;
  if (load3D && !allow3D) {
    legacyToggle.hidden = legacyToggle.disabled = false;
    legacyToggle.setAttribute('aria-label', 'Switch to 3D view');
    legacyToggle.title = 'Switch to 3D view';
    legacyToggle.addEventListener('click', load3D);
  } else if (allow3D) {
    legacyToggle.addEventListener('click', () => {
      const next = legacyToggle.getAttribute('aria-pressed') === 'true' ? '3d' : '2d';
      const url = new URL(location.href);
      url.searchParams.set('view', next);
      history.replaceState(null, '', url);
      setMode(next);
    });
  }
  if (allow3D || load3D) {
    window.addEventListener('keydown', event => {
      if (event.key !== 'F3' || event.altKey || event.ctrlKey || event.metaKey || event.shiftKey ||
          (event.target !== canvas && event.target !== document.body) ||
          document.querySelector('dialog[open], #player-options[open]')) return;
      event.preventDefault();
      event.stopImmediatePropagation();
      if (!event.repeat) legacyToggle.click();
    }, { capture: true });
  }
  if (release) {
    wasm.crystal_configure_text_view(false, 80, 40, true);
    setMode(allow3D && startIn3D ? '3d' : '2d', explicitView);
    return { setMode };
  }
  styleButton.addEventListener('click',()=>{
    painted=!painted;storage.setItem('geothite.tui.view',painted?'painted':'text');
    previousHtml=previousDetail=undefined;setMode('tui');
  });
  surface.addEventListener('pointerdown',()=>canvas.focus({preventScroll:true}));
  // Docking chat and changing the control layout can resize the stage without
  // resizing the browser. Reuse the same Rust terminal and its current view.
  if (window.ResizeObserver) {
    new window.ResizeObserver(() => {
      if (mode === 'tui' && !document.hidden) configure();
    }).observe(surface);
  }
  window.addEventListener('resize',()=>{previousHtml=previousDetail=undefined;configure();});
  document.addEventListener('visibilitychange',()=>{configure();sample();});
  window.addEventListener('pagehide',()=>{clearTimeout(timer);dispose?.();});
  const explicit=new URLSearchParams(location.search).get('view');
  if(!allow3D&&explicit==='3d') {
    const url=new URL(location.href);url.searchParams.set('view','2d');history.replaceState(null,'',url);
  }
  const hasView = ['2d','3d','tui'].includes(explicit);
  const initial = allow3D && startIn3D && !hasView ? '3d' :
    preferredRendererView(location, storage, legacyToggle.getAttribute('aria-pressed') === 'true', allow3D, northstar);
  setMode(initial, hasView);
  return {setMode};
}
