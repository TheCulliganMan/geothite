import assert from 'node:assert/strict';
import { createHash } from 'node:crypto';
import test from 'node:test';
import { documentPolicy } from '../tools/northstar-policy.mjs';

test('the CSP pins final inline code without treating the recording catalog as script', () => {
  const policy = documentPolicy(
    '<script src="/northstar/home.js"></script><script type="application/json">[]</script>' +
    '<script type="module">start();\r\n</script><style>body{margin:0}</style>', '/player.html');
  const hash = text => createHash('sha256').update(text).digest('base64');
  assert.deepEqual(policy.scripts, [hash('start();\n')]);
  assert.deepEqual(policy.styles, [hash('body{margin:0}')]);
});

test('guide templates cannot bring scripts or executable links into the shell', () => {
  for (const html of ['<script>start()</script>', '<img onerror="run()">',
    '<a href="javascript:run()">Open</a>', '<iframe srcdoc="x"></iframe>']) {
    assert.throws(() => documentPolicy('<template>' + html + '</template>', '/pokedex/index.html'));
  }
  assert.doesNotThrow(() => documentPolicy(
    '<template><a href="/#play">Play</a><img src="/pokedex/card.png"></template>', '/pokedex/index.html'));
});

test('only explicitly configured shell pages request the analytics policy', () => {
  const tag = '<meta name="northstar-analytics" content="' + 'a'.repeat(32) + '">';
  assert.equal(documentPolicy(tag, '/index.html').analytics, true);
  assert.equal(documentPolicy(tag, '/player.html').analytics, undefined);
  assert.equal(documentPolicy('', '/index.html').analytics, undefined);
});
