import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { join } from 'node:path';
import test from 'node:test';
import { Script } from 'node:vm';

import { atlasPage, studioPage } from '../tools/northstar-scenery.mjs';

function catalog(page) {
  return JSON.parse(page.match(/<script>window\.models=([\s\S]*?);<\/script>/)[1]);
}

test('studio removes the two records and keeps other model bytes and order', () => {
  const boat = { id: 'cutter', file: 'cutter.glb', data: 'zLoonMK/' };
  const tree = { id: 'maple', file: 'maple.glb', collection: 'Nature' };
  const models = [boat, { id: 'loon' }, { id: 'chick' }, tree];
  const source = '<script>window.models=' + JSON.stringify(models) + ';</script>';
  const page = studioPage(source);
  assert.deepEqual(catalog(page), [boat, tree]);
  assert.equal(studioPage(page), page);
  assert.throws(() => studioPage('<script>window.models=[];</script>'), /Empty/);
});

test('atlas removes builders, calls and both animations while keeping neighboring code', () => {
  // Exercise just the bundle boundaries, without embedding the exported art.
  const source = [
    'var br=1055266,fu=727328,b=finishBird;function Cs(i){i.updateMatrixWorld()}',
    'const models={...land,loon:np,chick:ip};',
    'if(i===0){H("buoy"),H("loon",1),H("chick",2),H("chick",3)}if(i===1){T(0)}',
    'for(let n of floats){if(n.name.startsWith("loon")){continue}n.position.y=.011+wave}',
    'let views=[["Pier"],["Loon family",1],["Bird\\u2019s-eye view"]];',
    'let tilt=gn===0&&mn===0?.215:gn===0&&mn===3?-.61:.08;',
    'var wr=He();for(let i=0;i<7;i++){wing(i)}Oo.add(wr);var gc=He();Oo.add(gc);',
    'function move(){steam();wr.position.set(10*Math.sin(t));wr.visible=gn!==1}function bu(){xe.updateMatrixWorld()}',
  ].join('\n');
  const output = atlasPage(source);
  new Script(output);
  assert.doesNotMatch(output, /loon|chick|bird|wing|\bwr\b/i);
  assert.ok(output.includes('H("buoy")}if(i===1){T(0)}'));
  assert.ok(output.includes('n.position.y=.011+wave'));
  assert.ok(output.includes('[["Pier"],["Aerial view"]]'));
  assert.ok(output.includes('gn===0&&mn===0?.215:.08'));
  assert.ok(output.includes('var gc=He();Oo.add(gc);'));
  assert.ok(output.includes('steam();}function bu()'));
  assert.equal(atlasPage(output), output);
  assert.throws(() => atlasPage(source.replace('function Cs', 'function X')), /model builders/);
});

const media = process.env.CRYSTAL_NORTHSTAR_ASSETS;
test('external atlas and studio scripts parse and retain all other models', {
  skip: !media && 'Set CRYSTAL_NORTHSTAR_ASSETS to the external North Star export',
}, () => {
  const read = name => readFileSync(join(media, name, 'index.html'), 'utf8');
  const atlas = atlasPage(read('atlas'));
  const source = read('studio');
  const studio = studioPage(source);
  assert.deepEqual(catalog(studio), catalog(source).filter(m => !['loon', 'chick'].includes(m.id)));
  assert.doesNotMatch(atlas, /loon|chick|finishBird|five camera views|mn===3/);
  assert.doesNotMatch(atlas, /\bwr\b/);
  for (const html of [atlas, studio]) {
    const scripts = [...html.matchAll(/<script>([\s\S]*?)<\/script>/g)];
    assert.ok(scripts.length);
    for (const [, script] of scripts) new Script(script);
  }
});
