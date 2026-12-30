import test from 'node:test';
import assert from 'node:assert/strict';
import fs from 'node:fs';
import { JSDOM } from 'jsdom';
import { createSaveLink, readSaveLink, mountSaveManagement } from './save-management.js';

const bytes = new TextEncoder().encode('current Rust save snapshot '.repeat(200));
test('bookmark links round-trip and strip authentication and remote server parameters', async () => {
  const link = await createSaveLink(bytes, 'https://game.example/?multiplayer_token=SECRET&multiplayer_player_id=42&multiplayer_server=wss://other.example#old');
  const url = new URL(link);
  assert.equal(url.search, '');
  assert.equal(link.includes('SECRET'), false);
  assert.deepEqual(await readSaveLink(url.hash), bytes);
  assert.equal(new URL(await createSaveLink(bytes, 'https://game.example/?multiplayer=off')).search, '?multiplayer=off');
  const embedded = new URL(await createSaveLink(bytes, 'https://game.example/player.html?view=2d&multiplayer=off'));
  assert.equal(embedded.pathname + embedded.search, '/?multiplayer=off');
  assert.deepEqual(await readSaveLink(embedded.hash), bytes);
});
test('bad, unsupported and excessive share payloads are rejected', async () => {
  for (const hash of ['#geothite-save=2.abc', '#geothite-save=1.!!!', '#geothite-save=1.abc', '#geothite-save=1.' + 'a'.repeat(64000)]) {
    await assert.rejects(readSaveLink(hash));
  }
  await assert.rejects(createSaveLink(new Uint8Array(4 * 1024 * 1024 + 1), 'https://game.example'));
  const huge = new Uint8Array(4 * 1024 * 1024 + 1);
  const compressed = new Uint8Array(await new Response(new Blob([huge]).stream().pipeThrough(new CompressionStream('gzip'))).arrayBuffer());
  await assert.rejects(readSaveLink('#geothite-save=1.' + Buffer.from(compressed).toString('base64url')), /4 MB/);
});
function harness(url = 'https://game.example', { navigation, saveError } = {}) {
  const dom = new JSDOM(fs.readFileSync(new URL('./index.html', import.meta.url), 'utf8'), { url });
  const {window} = dom, {document} = window;
  const dialog = document.querySelector('#save-games-dialog');
  dialog.showModal = () => { dialog.open = true; };
  dialog.close = () => { dialog.open = false; };
  let result, imported = 0, deleted = 0, invalid = false;
  const current = { save: {trainer:'KRIS',trainer_id:24}, can_save:true, can_replace:true };
  let snapshot = bytes;
  const actions = [];
  const wasm = {
    crystal_save_manager_open() {}, crystal_save_manager_close() {},
    crystal_save_manager_request(action) {
      actions.push(action);
      result = action === 'status' ? current
        : action === 'inspect' ? invalid ? {error:'Different pack'} : {save:{trainer:'NOVA',trainer_id:77}}
        : {};
      if (action === 'import') imported++;
      if (action === 'delete') deleted++;
      if (action === 'save' && saveError) result = { error: saveError };
      else if (action === 'save') snapshot = new TextEncoder().encode('newer progress');
    },
    crystal_save_manager_poll: () => JSON.stringify({result}),
    crystal_save_manager_take_bytes: () => snapshot,
  };
  const manager = mountSaveManagement(wasm, { document, window: navigation ?? window });
  return { dom, document, dialog, manager, actions, current, get imported(){return imported},get deleted(){return deleted},set invalid(value){invalid=value} };
}
const settle = () => new Promise(resolve => setTimeout(resolve, 30));
for (const saveError of [null, 'Unable to write save']) test('3D resumes only after saving the current slot (' + (saveError ?? 'success') + ')', async t => {
  const url = 'https://game.example/player.html?multiplayer=on&view=2d';
  const frameElement = {};
  const destinations = [];
  const navigation = {
    frameElement, addEventListener() {},
    location: { href: url, hash: '', replace: value => destinations.push(value.href) },
  };
  const h = harness(url, { navigation, saveError });
  t.after(() => h.dom.window.close());
  const prompt = h.document.querySelector('#load-3d');
  prompt.showModal = () => { prompt.open = true; };
  const slot = { playerId: '42', pack: 'a'.repeat(64) };
  await h.manager.switchTo3D(slot);
  assert.equal(frameElement.northstarResume, undefined);
  assert.deepEqual(destinations, []);
  prompt.querySelector('[data-switch]').click();
  await new Promise(setImmediate);
  assert.deepEqual(h.actions, ['status', 'save']);
  if (saveError) {
    assert.equal(frameElement.northstarResume, undefined);
    assert.deepEqual(destinations, []);
    assert.equal(prompt.querySelector('[role=status]').textContent, saveError);
    assert.equal(prompt.querySelector('[data-stay]').disabled, false);
  } else {
    assert.deepEqual(frameElement.northstarResume, slot);
    assert.deepEqual(destinations, ['https://game.example/player.html?multiplayer=on&view=3d']);
  }
});
test('the first 3D switch blocks unsafe states and lets the player decline a save', async t => {
  const h = harness();
  t.after(() => h.dom.window.close());
  const prompt = h.document.querySelector('#load-3d');
  prompt.showModal = () => { prompt.open = true; };
  prompt.close = () => { prompt.open = false; prompt.onclose(); };
  const stay = prompt.querySelector('[data-stay]');
  const proceed = prompt.querySelector('[data-switch]');
  h.current.can_save = h.current.can_replace = false;
  await h.manager.switchTo3D({});
  assert.equal(proceed.hidden, true);
  assert.match(prompt.textContent, /Return to the map/);
  stay.click();
  h.current.can_save = h.current.can_replace = true;
  await h.manager.switchTo3D({});
  assert.equal(proceed.hidden, false);
  stay.click();
  assert.deepEqual(h.actions, ['status', 'status']);
  assert.equal(prompt.open, false);
});
test('save UI supports saving and requires explicit deletion confirmation', async () => {
  const h = harness();
  try {
    await h.manager.open(); assert.equal(h.dialog.open, true);
    assert.match(h.document.querySelector('[data-summary]').textContent,/KRIS/);
    h.document.querySelector('[data-action=save]').click(); await settle();
    assert.ok(h.actions.includes('save'));
    h.document.querySelector('[data-action=delete]').click();
    assert.equal(h.deleted,0);
    assert.equal(h.document.querySelector('[data-confirm]').textContent, 'Delete & restart');
    assert.equal(h.document.activeElement, h.document.querySelector('[data-cancel]'));
    h.document.querySelector('[data-cancel]').click(); assert.equal(h.deleted,0);
    assert.equal(h.document.activeElement, h.document.querySelector('[data-action=delete]'));
    h.document.querySelector('[data-action=delete]').click();
    h.document.querySelector('[data-confirm]').click(); await settle(); assert.equal(h.deleted,1);
    h.manager.close(); assert.equal(h.dialog.open,false);
  } finally { h.dom.window.close(); }
});
test('opening a shared bookmark previews it without overwriting a save', async () => {
  const h = harness(await createSaveLink(bytes,'https://game.example'));
  try {
    for(let i=0;i<50&&!h.actions.includes('inspect');i++) await settle();
    assert.ok(h.actions.includes('inspect'));
    assert.equal(h.imported,0);
    assert.equal(h.dom.window.location.hash,'');
    assert.match(h.document.querySelector('[data-confirmation] p').textContent,/NOVA/);
    assert.equal(h.document.querySelector('[data-confirm]').textContent, 'Restore & restart');
    assert.equal(h.document.activeElement, h.document.querySelector('[data-cancel]'));
    h.document.querySelector('[data-confirm]').click(); await settle();
    assert.equal(h.imported,1);
  } finally { h.dom.window.close(); }
});

test('save availability explains blocked actions and preserves access to backups', async t => {
  const h = harness();
  t.after(() => h.dom.window.close());
  const save = h.dialog.querySelector('[data-action=save]');
  const file = h.dialog.querySelector('input[type=file]');
  const hint = () => h.document.getElementById(save.getAttribute('aria-describedby'))?.textContent ?? '';
  h.current.can_save = h.current.can_replace = false;
  await h.manager.open();
  assert.equal(save.disabled, true);
  assert.equal(file.disabled, true);
  assert.equal(h.dialog.querySelector('[data-action=delete]').disabled, true);
  assert.equal(h.dialog.querySelector('[data-action=download]').disabled, false);
  assert.equal(h.dialog.querySelector('[data-action=share]').disabled, false);
  assert.match(hint(), /map/);
  h.manager.close();
  h.current.save = null;
  h.current.can_replace = true;
  await h.manager.open();
  assert.match(hint(), /Start or continue/);
  assert.equal(file.disabled, false, 'the title screen allows restoring a backup');
  assert.equal(h.dialog.querySelector('[data-action=download]').disabled, true);
  h.manager.close();
  h.current.can_save = true;
  await h.manager.open();
  assert.equal(save.disabled, false);
  assert.equal(hint(), '');
});

test('an unreadable replacement file disarms any prior restore or delete', async t => {
  const h = harness();
  t.after(() => h.dom.window.close());
  await h.manager.open();
  const file = h.dialog.querySelector('input[type=file]');
  const confirmation = h.dialog.querySelector('[data-confirmation]');
  const choose = async selected => {
    Object.defineProperty(file, 'files', { value: [selected], configurable: true });
    file.dispatchEvent(new h.dom.window.Event('change'));
    await new Promise(setImmediate);
  };
  await choose({ size: bytes.length, arrayBuffer: async () => bytes.buffer });
  assert.equal(confirmation.hidden, false);
  await choose({ size: 4 * 1024 * 1024 + 1 });
  assert.match(h.dialog.querySelector('[role=status]').textContent, /4 MB/);
  assert.equal(confirmation.hidden, true);
  h.dialog.querySelector('[data-confirm]').click();
  assert.equal(h.imported, 0);
  h.dialog.querySelector('[data-action=delete]').click();
  await choose({ size: 200, arrayBuffer: async () => { throw Error('Cannot read that file'); } });
  assert.equal(confirmation.hidden, true);
  h.dialog.querySelector('[data-confirm]').click();
  assert.equal(h.deleted, 0);
  await choose({ size: bytes.length, arrayBuffer: async () => bytes.buffer });
  assert.equal(confirmation.hidden, false);
  h.dialog.querySelector('[data-confirm]').click();
  assert.equal(h.imported, 1);
});

test('Save now retires the previous share link and the next copy contains the new progress', async t => {
  const h = harness();
  t.after(() => h.dom.window.close());
  await h.manager.open();
  const link = h.dialog.querySelector('[data-link]');
  const box = h.dialog.querySelector('[data-link-box]');
  const share = async () => {
    h.dialog.querySelector('[data-action=share]').click();
    for (let i = 0; i < 50 && box.hidden; i++) await settle();
    assert.equal(box.hidden, false);
    return readSaveLink(new URL(link.value).hash);
  };
  assert.deepEqual(await share(), bytes);
  h.dialog.querySelector('[data-action=delete]').click();
  h.dialog.querySelector('[data-action=save]').click();
  await new Promise(setImmediate);
  assert.equal(h.dialog.querySelector('[data-confirmation]').hidden, true);
  assert.match(h.dialog.querySelector('[data-action=save]').nextElementSibling.textContent, /saved in this browser/);
  assert.equal(box.hidden, true);
  assert.equal(box.open, false);
  assert.equal(link.value, '');
  assert.equal(new TextDecoder().decode(await share()), 'newer progress');
});
