// The validated native portrait ink layers and the immutable web assets share
// the same exact source CRCs and authored four-ink output. No global retinting.
import assert from 'node:assert/strict';
import { createHash } from 'node:crypto';
import { readFileSync } from 'node:fs';

const root = new URL('../planning/minnesota/pokemon/native-craft-20261227/', import.meta.url);
const sha = data => createHash('sha256').update(data).digest('hex');

export function loadSpriteCraft() {
  const manifest = JSON.parse(readFileSync(new URL('manifest.json', root), 'utf8'));
  assert.equal(manifest.schema_version, 1);
  const assets = new Map();
  for (const view of manifest.views) {
    assert(/^(mitwist|mispair|shawlter)$/.test(view.species));
    for (const entry of view.files) {
      assert(/^mn-16[345]-(?:front|back)(?:-shiny)?\.png$/.test(entry.name));
      assert(!assets.has(entry.name));
      const bytes = readFileSync(new URL('sprites/' + entry.name, root));
      assert.equal(sha(bytes), entry.sha256, entry.name + ' authored sprite hash');
      assert.equal(bytes.readUInt32BE(16), view.size);
      assert.equal(bytes.readUInt32BE(20), view.size);
      assets.set(entry.name, bytes);
    }
  }
  assert.equal(assets.size, 12);
  const fingerprint = sha(Buffer.concat([...assets.values()])).slice(0, 20);
  return { assets, prefix: 'releases/northstar-art-' + fingerprint + '/sprites/' };
}
export function craftSpriteUrl(craft, url) {
  const match = /^\/pokedex\/releases\/[\w-]+\/sprites\/([^/?]+\.png)(?:\?[^#]*)?$/.exec(url);
  if (!match || !craft.assets.has(match[1])) return url;
  return '/pokedex/' + craft.prefix + match[1];
}
