import assert from 'node:assert/strict';
import test from 'node:test';
import { JSDOM } from 'jsdom';
import { mountWhispers } from './whisper.js';

function composer(t) {
  const { window } = new JSDOM(`<button aria-label="Open chat"></button><button data-tab="chat">Chat</button>
    <form><select><option>trade</option></select><input placeholder="Say something…"></form>`);
  t.after(() => window.close());
  const { document } = window;
  const input = document.querySelector('input');
  const select = document.querySelector('select');
  const toggle = document.querySelector('button');
  const whispers = mountWhispers({ document, panel: document.body, selfUserId: 'me', input, select, toggle });
  return { document, input, select, toggle, whispers, chip: document.querySelector('.whisper-recipient') };
}

test('switching between trainers with the same display name isolates each draft by ID', t => {
  const { document, input, select, whispers, chip } = composer(t);
  input.value = 'Offering a trade';
  whispers.start('a', 'Alex');
  assert.equal(input.value, '');
  input.value = 'For the first Alex';
  whispers.start('b', 'Alex');
  assert.equal(input.value, '');
  input.value = 'For the second Alex';
  whispers.start('a', 'Alex');
  assert.equal(input.value, 'For the first Alex');
  assert.equal(select.hidden, true);
  assert.deepEqual(whispers.compose(), { channel: 'whisper', target_user_id: 'a' });
  input.value = '';
  whispers.sent(whispers.compose());
  assert.equal(whispers.active(), 'a');
  chip.click();
  assert.equal(document.activeElement, input);
  assert.equal(input.value, 'Offering a trade');
  assert.equal(input.placeholder, 'Say something…');
  assert.equal(select.hidden, false);
  assert.deepEqual(whispers.compose(), { channel: 'trade', target_user_id: null });
  whispers.start('b');
  assert.equal(input.value, 'For the second Alex');
  whispers.start('a');
  assert.equal(input.value, '');
});

test('new whispers never change the recipient, and private names are plain text', t => {
  const { chip, whispers, toggle, document } = composer(t);
  const outgoing = { channel: 'whisper', from_user_id: 'me', target_user_id: 'a' };
  const incoming = { channel: 'whisper', from_user_id: 'b', from_display_name: 'Robin', target_user_id: 'me' };
  whispers.sent(outgoing);
  assert.equal(whispers.describe(outgoing).name, 'a');
  whispers.remember('a', '<img>');
  assert.equal(chip.querySelector('img'), null);
  assert.equal(chip.querySelector('.whisper-name').textContent, 'To <img>');
  assert.deepEqual(whispers.describe(outgoing), { user: 'a', name: '<img>', label: 'Whisper to' });
  whispers.observe(outgoing, false);
  whispers.observe(incoming, true);
  whispers.observe({ ...incoming, channel: 'say' }, false);
  assert.equal(document.querySelectorAll('.whisper-unread:not([hidden])').length, 0);
  whispers.observe(incoming, false);
  assert.equal(toggle.getAttribute('aria-label'), 'Open chat, 1 unread whisper');
  assert.equal(whispers.active(), 'a');
  assert.deepEqual(whispers.describe(incoming), { user: 'b', name: 'Robin', label: 'Whisper from' });
  for (let i = 0; i < 99; ++i) whispers.observe(incoming, false);
  for (const badge of document.querySelectorAll('.whisper-unread')) assert.equal(badge.textContent, '99+');
  whispers.markRead();
  assert.equal(document.querySelectorAll('.whisper-unread:not([hidden])').length, 0);
  assert.equal(toggle.getAttribute('aria-label'), 'Open chat');
});
