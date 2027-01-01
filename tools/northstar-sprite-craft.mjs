// The validated native portrait ink layers and the immutable web assets share
// the same exact source CRCs and authored four-ink output. No global retinting.
import assert from 'node:assert/strict';
import { createHash } from 'node:crypto';
import { readFileSync } from 'node:fs';

const root = new URL('../planning/minnesota/pokemon/native-craft-20261227/', import.meta.url);
const sha = data => createHash('sha256').update(data).digest('hex');
// These species keep their original rear portraits from the guide export.
const frontOnly = {
  bunjant: 'mn-098', verdigrim: 'mn-319', babehemoth: 'mn-095', mosquitan: 'mn-153',
  trailpup: 'mn-331', pathfang: 'mn-332', waywolf: 'mn-333', zizalith: 'mn-015',
};
const species = {
  ...frontOnly,
  mitwist: 'mn-163', mispair: 'mn-164', shawlter: 'mn-165',
  hushbat: 'mn-334', deepulse: 'mn-335', noctector: 'mn-336',
  pikeling: 'mn-263', pikeman: 'mn-264', musketunge: 'mn-265',
  driftpeg: 'mn-128', fencicle: 'mn-129', rimeguard: 'mn-130',
  settkit: 'mn-348', braclaw: 'mn-349', riftmaul: 'mn-350',
  wadebud: 'mn-295', rakehorn: 'mn-296', marshrack: 'mn-297',
  owletch: 'mn-325', hollowl: 'mn-326', gloamowl: 'mn-327',
};

export function loadSpriteCraft() {
  const manifest = JSON.parse(readFileSync(new URL('manifest.json', root), 'utf8'));
  assert.equal(manifest.schema_version, 1);
  const assets = new Map();
  const normal = new Map();
  const expected = new Set();
  for (const [name, id] of Object.entries(species)) {
    for (const side of Object.hasOwn(frontOnly, name) ? ['front'] : ['front', 'back']) {
      expected.add(id + '-' + side + '.png');
      expected.add(id + '-' + side + '-shiny.png');
    }
  }
  for (const view of manifest.views) {
    assert.equal(view.id, species[view.species]);
    const id = view.id.toUpperCase().replace('-', '_');
    if (normal.has(id)) assert.deepEqual(normal.get(id), view.normal_rgb555);
    normal.set(id, view.normal_rgb555);
    for (const entry of view.files) {
      assert(entry.name === view.id + '-' + view.view + '.png' || entry.name === view.id + '-' + view.view + '-shiny.png');
      assert(expected.delete(entry.name), 'Unexpected or duplicate sprite ' + entry.name);
      const bytes = readFileSync(new URL('sprites/' + entry.name, root));
      assert.equal(sha(bytes), entry.sha256, entry.name + ' authored sprite hash');
      assert.equal(bytes.readUInt32BE(16), view.size);
      assert.equal(bytes.readUInt32BE(20), view.size);
      assets.set(entry.name, bytes);
    }
  }
  assert.equal(expected.size, 0, 'Missing sprites ' + [...expected].join(', '));
  const fingerprint = sha(Buffer.concat([...assets.values()])).slice(0, 20);
  return { assets, normal, prefix: 'releases/northstar-art-' + fingerprint + '/sprites/' };
}
export function craftSpriteUrl(craft, url) {
  const match = /^\/pokedex\/(?:releases\/[\w-]+\/)?sprites\/([^/?]+\.png)(?:\?[^#]*)?$/.exec(url);
  if (!match || !craft.assets.has(match[1])) return url;
  return '/pokedex/' + craft.prefix + match[1];
}

// Both fresh exports and previously staged pages can carry older portrait URLs.
export function applySpriteCraft(craft, root, record = () => {}) {
  function update(node, key, value) {
    const old = node.getAttribute(key);
    if (old === value) return;
    record('sprite.' + key, old, value);
    node.setAttribute(key, value);
  }
  for (const image of root.querySelectorAll('img')) {
    for (const attr of [...image.attributes]) {
      update(image, attr.name, craftSpriteUrl(craft, attr.value));
    }
  }
  const words = craft.normal.get(root.dataset.species);
  if (!words) return;
  root.querySelectorAll('#palette-normal i').forEach((swatch, i) => {
    const hex = '#' + [0, 5, 10].map(shift => {
      const c = (words[i] >> shift) & 31;
      return ((c << 3) | (c >> 2)).toString(16).padStart(2, '0');
    }).join('');
    update(swatch, 'style', '--swatch:' + hex);
    update(swatch, 'title', hex);
  });
}
