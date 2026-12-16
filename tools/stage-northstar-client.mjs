// Explicit production inputs. A new file under web-client must not become
// public simply because its name ends in .js or .css.
import { copyFile, lstat, mkdir } from 'node:fs/promises';
import { existsSync } from 'node:fs';
import { join } from 'node:path';

export const playerAssets = [
  'asset-progress.js', 'audio-unlock.js', 'audio-worker-client.js', 'browser-session.js',
  'game-gestures.js', 'gamepad-controls.js', 'link-club.js', 'player-customization.js',
  'player-display.js', 'player-safety.js', 'save-management.js', 'server-clock.js', 'session-controls.js',
  'social-chat.js', 'touch-controls.js', 'view-navigation.js', 'view-preference.js',
  'view-toggle.js', 'webmcp.js', 'whisper.js',
  'loading-progress.css', 'mobile-player.css', 'northstar-player.css', 'player-customization.css',
  'player-display.css', 'save-management.css', 'social-chat.css', 'view-navigation.css',
];
export const shellAssets = [
  'northstar/companion.css', 'northstar/home.css', 'northstar/home.js',
  'northstar/cry.js', 'northstar/sounds.js',
];

export async function stageClient(output, production) {
  await mkdir(join(output, 'northstar'), { recursive: true });
  const files = [...shellAssets];
  if (production) {
    // A re-staged, versioned player already owns its JS and worker pair.
    if (!existsSync(join(output, 'renderer-bundles.json'))) {
      files.push(...playerAssets, 'renderer-bundle.js', 'audio-worker.js');
    }
  } else {
    // Local previews stage their own renderer, including optional 3D workers.
    files.push('audio-unlock.js');
  }
  for (const file of files) {
    const source = new URL('../web-client/' + file, import.meta.url);
    if (!(await lstat(source)).isFile()) throw new Error('Expected a regular client asset: ' + file);
    await copyFile(source, join(output, file));
  }
}

if (import.meta.main) {
  if (process.argv.length !== 3) throw new Error('Usage: node tools/stage-northstar-client.mjs WEB_DIRECTORY');
  await stageClient(process.argv[2], process.env.CRYSTAL_NORTHSTAR_RELEASE === '1');
}
