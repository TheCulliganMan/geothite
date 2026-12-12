// The model studio derives its collection buttons, downloads and counters
// from this array. Only inspect metadata. A model ID can also occur by
// coincidence inside the encoded bytes of an unrelated GLB.
export function studioPage(page) {
  const prefix = '<script>window.models=';
  const start = page.indexOf(prefix);
  const end = page.indexOf(';</script>', start);
  if (start < 0 || end < 0) throw new Error('Missing North Star studio model catalog');
  const offset = start + prefix.length;
  const models = JSON.parse(page.slice(offset, end));
  const keep = models.filter(model => model.id !== 'loon' && model.id !== 'chick');
  if (!keep.length) throw new Error('Empty North Star studio model catalog');
  if (keep.length === models.length) return page;
  const catalog = JSON.stringify(keep).replaceAll('<', '\\u003c');
  return page.slice(0, offset) + catalog + page.slice(end);
}

// Ice-Out's standalone atlas constructs its scene inside a bundled script.
// Match each private section at both ends, keeping the following shared
// function or animation intact. Stop staging if a new export changes a
// boundary so it cannot silently lose other models or ship orphaned calls.
function omit(page, section, first, next) {
  const start = page.indexOf(first);
  const after = start + first.length;
  const end = next ? page.indexOf(next, after) : after;
  if (start < 0 || end < 0 || page.includes(first, after)) {
    throw new Error('Unrecognized North Star atlas export at ' + section);
  }
  return page.slice(0, start) + page.slice(end);
}

export function atlasPage(page) {
  const birds = /finishBird|\b(?:loon|chick)\b/i;
  if (birds.test(page)) {
    page = omit(page, 'model builders', 'var br=1055266,fu=727328,', 'function Cs(i){i.updateMatrixWorld');
    page = omit(page, 'model registry', ',loon:np,chick:ip');
    page = omit(page, 'harbor placements', ',H("loon",', '}if(i===1){T(');
    page = omit(page, 'harbor animation', 'if(n.name.startsWith("loon")', 'n.position.y=.011+');
    page = omit(page, 'harbor camera', ',["Loon family",', ',["Bird\\u2019s-eye view"');
    // The new fourth view uses the ordinary walk pitch.
    page = omit(page, 'walk pitch', 'gn===0&&mn===3?-.61:');
    page = page.replace('try five camera views in each', 'use the arrows to change views');
  }
  // The seven gulls have no model IDs. Their mesh and animation are
  // separate from both the floating objects and the train's steam.
  if (page.includes('var wr=He();') || page.includes('wr.visible=gn')) {
    page = omit(page, 'flock mesh', 'var wr=He();for(let i=0;i<7;i++){', 'var gc=He();Oo.add(gc);');
    page = omit(page, 'flock animation', 'wr.position.set(10*Math.sin(', '}function bu(){xe.updateMatrixWorld');
  }
  if (birds.test(page) || /\bwr\b/.test(page)) {
    throw new Error('Unexpected wildlife reference in North Star atlas export');
  }
  return page.replaceAll('Bird\\u2019s-eye view', 'Aerial view');
}
