// Shared by browser checks that seed a disposable save or reload a fresh one.
import assert from 'node:assert/strict';

export async function attachGameBridge(frame) {
  await frame.evaluate(async () => {
    const module = new URL(window.__crystalRendererBundle.module, document.baseURI);
    const { createGameBridge } = await import('/webmcp.js');
    window.testWasm = await import(module);
    window.testBridge = createGameBridge(window.testWasm, { timeoutMs: 60000 });
  });
}

export const observe = frame => frame.evaluate(() => window.testBridge.execute({ kind: 'observe' }));
export const press = (frame, button, frames = 1) => frame.evaluate(
  command => window.testBridge.execute(command), { kind: 'press', button, frames },
);

export async function continueBrowserSave(frame, { expectIntro = false } = {}) {
  let state = await observe(frame);
  if (expectIntro) assert.equal(state.status.screen, 'intro', 'reload plays the opening film');
  for (let step = 0; step < 32 && !state.observe.text.includes('NEW GAME'); step++) {
    assert.match(state.status.screen, /^(intro|title)$/, 'a save must not bypass the opening');
    state = await press(frame, 'start');
  }
  assert.equal(state.status.screen, 'title');
  assert.match(state.observe.text, /NEW GAME/);
  assert.match(state.observe.text, /^> CONTINUE$/m, 'Continue is selected for the saved game');

  // The summary stays on the title screen for an authored delay. Stop sending
  // input as soon as the restored scene owns it, including battle fixtures.
  for (let step = 0; step < 8 && state.status.screen === 'title'; step++) {
    state = await press(frame, 'a');
    assert.equal(state.recent_events.error, null);
  }
  assert.match(state.status.screen, /^(overworld|battle)$/, 'Continue must restore the fixture');
  return state;
}
