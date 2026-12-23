// The native title wraps every 480 frames. Sample that eight-second cycle
// at 15 Hz, moving the authored SVG layers in whole source pixels.
(() => {
  const scene = document.querySelector('.lake');
  if (!scene) return;
  const reduced = matchMedia('(prefers-reduced-motion: reduce)');
  const layers = [];
  function layer(selector, paint) {
    scene.querySelectorAll(selector).forEach((node, i) => {
      const transform = node.getAttribute('transform');
      const opacity = node.getAttribute('opacity');
      const set = (key, value) => {
        if (value === null) node.removeAttribute(key);
        else if (node.getAttribute(key) !== String(value)) node.setAttribute(key, value);
      };
      layers.push(phase => {
        if (phase === null) {
          set('transform', transform);
          set('opacity', opacity);
          return;
        }
        const wave = (cycles, offset = 0) => Math.sin(phase * cycles + offset);
        const [x, y, light] = paint(wave, i);
        if (x || y || transform !== node.getAttribute('transform'))
          set('transform', x || y ? 'translate(' + Math.round(x) + ' ' + Math.round(y) + ') ' + (transform || '') : transform);
        if (light !== undefined) set('opacity', (Number(opacity ?? 1) * light).toFixed(2));
      });
    });
  }
  // Use the high/low bands and ray phase from northstar_shore::aurora.
  // Keep the original silhouette at rest. Displace each horizontal step
  // independently so a wave moves along the curtain without scaling it.
  const light = scene.querySelector('#polar-light');
  const outline = light.getAttribute('d');
  const start = outline.match(/^M-?\d+ -?\d+/)[0];
  let [x, y] = start.slice(1).split(' ').map(Number);
  const steps = [];
  for (const [, command, amount] of outline.matchAll(/([HhVv])(-?\d+)/g)) {
    if (command === 'v' || command === 'V') y = (command === 'v' ? y : 0) + Number(amount);
    else {
      const end = (command === 'h' ? x : 0) + Number(amount);
      steps.push({ end, y, u: (x + end) / 400 });
      x = end;
    }
  }
  layers.push(phase => {
    if (phase === null) return light.setAttribute('d', outline);
    let path = start;
    for (const { end, y, u } of steps) {
      const high = Math.sin(u * 8 + Math.sin(phase) * .6) - Math.sin(u * 8);
      const low = Math.sin(u * 6 + 2 + Math.cos(phase) * .9) - Math.sin(u * 6 + 2);
      path += 'V' + (y < 0 ? y : Math.round(y + 5 * high + 4 * low)) + 'H' + end;
    }
    light.setAttribute('d', path + 'z');
  });
  layer('.northern-lights use', (wave, i) => [
    5 * wave(1, i * 1.8), 2 * wave(2, i * 2), .84 + .16 * wave(2, i * 141 / 4),
  ]);
  layer('.glints use, .fireflies use, use[href="#star"]', (wave, i) =>
    [0, 0, .64 + .36 * wave(2 + i % 3, i * 2.4)]);
  layer('.sun-trail, .wave', (wave, i) =>
    [2 * wave(4, i * 7), 0, .85 + .15 * wave(4, i)]);
  layer('.lamp, .beam', wave => [0, 0, .42 + .58 * ((1 + wave(1)) / 2) ** 3]);
  layer('.canoe', wave => [1.5 * wave(1), .65 * wave(2)]);
  layer('.geese', wave => [5 * wave(1), 1.5 * wave(2)]);
  let visible = false, timer, frame = 0;
  function sync() {
    clearInterval(timer);
    if (reduced.matches) layers.forEach(draw => draw(null));
    else if (visible && !document.hidden && !window.frameElement?.hidden) timer = setInterval(() => {
      const phase = frame * Math.PI / 240;
      for (const draw of layers) draw(phase);
      frame = (frame + 4) % 480;
    }, 1000 / 15);
  }
  new IntersectionObserver(([entry]) => {
    visible = entry.isIntersecting;
    sync();
  }).observe(scene);
  document.addEventListener('visibilitychange', sync);
  document.addEventListener('northstar-visibility', sync);
  reduced.addEventListener('change', sync);
})();
