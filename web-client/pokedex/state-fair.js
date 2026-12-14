/* Playback controls only. All imagery comes from the native game renderer. */
window.mountStateFair = function mountStateFair(root, signal) {
  if (signal?.aborted) return;
  const on = (target, type, listener) => target.addEventListener(type, listener, { signal });
  const video = root.querySelector('[data-showcase-video]');
  const play = root.querySelector('[data-showcase-play]');
  const status = root.querySelector('[data-showcase-status]');
  if (!video || !play || !status) return;
  let pendingTime = null;
  function seek() {
    if (pendingTime === null || !Number.isFinite(video.duration)) return;
    video.currentTime = Math.min(pendingTime, Math.max(0, video.duration - 0.1));
    pendingTime = null;
  }
  async function start(seconds) {
    pendingTime = seconds;
    if (!video.getAttribute('src')) video.src = video.dataset.src;
    if (video.readyState >= 1) seek();
    video.scrollIntoView({ block: 'center', behavior: window.matchMedia?.('(prefers-reduced-motion: reduce)').matches ? 'auto' : 'smooth' });
    try { await video.play(); }
    catch {
      if (signal?.aborted) return;
      status.textContent = 'Playback could not start. Try Play again, or open the full video below.';
      play.hidden = false;
    }
  }
  on(video, 'loadedmetadata', seek);
  on(play, 'click', () => start(0));
  const startButton = root.querySelector('[data-showcase-start]');
  if (startButton) on(startButton, 'click', () => start(0));
  const chapters = [...root.querySelectorAll('[data-showcase-time]')];
  chapters.forEach(button => {
    on(button, 'click', () => start(Number(button.dataset.showcaseTime)));
  });
  on(video, 'timeupdate', () => {
    const chapter = chapters.findLast(button => Number(button.dataset.showcaseTime) <= video.currentTime);
    if (!chapter || chapter.hasAttribute('aria-current')) return;
    root.querySelector('[data-showcase-time][aria-current]')?.removeAttribute('aria-current');
    chapter.setAttribute('aria-current', 'time');
  });
  on(video, 'playing', () => { play.hidden = true; status.textContent = 'Playing State Fair. Use the video controls to pause or go full screen.'; });
  on(video, 'pause', () => { if (!video.ended) status.textContent = 'Paused. Resume with the video controls or choose a scene.'; });
  on(video, 'ended', () => { play.hidden = false; play.querySelector('strong').textContent = 'Replay State Fair'; status.textContent = 'Video ended. Choose a scene or replay.'; });
  on(video, 'error', () => { play.hidden = false; status.textContent = 'The video could not load. Try Play again, or open the full video below.'; });
  on(document, 'visibilitychange', () => { if (document.hidden) video.pause(); });
  on(window, 'pagehide', () => video.pause());
  signal?.addEventListener('abort', () => {
    pendingTime = null;
    if (!video.hasAttribute('src')) return;
    video.pause();
    video.removeAttribute('src');
    video.load();
  }, { once: true });
};

if (document.body?.dataset.page) window.mountStateFair(document);
