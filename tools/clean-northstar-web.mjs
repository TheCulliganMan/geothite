// Retire optional apps only from a staged Northstar site. Never recurse into
// user data, the separate Flygon dataset mount, or old symlinked releases.
import { lstatSync, readFileSync, readdirSync, realpathSync, rmdirSync, unlinkSync } from 'node:fs';
import { join, resolve } from 'node:path';

const info = path => lstatSync(path, { throwIfNoEntry: false });

function removeFiles(dir, matches, removeEmpty = false) {
  if (!info(dir)?.isDirectory()) return;
  for (const entry of readdirSync(dir, { withFileTypes: true })) {
    if (entry.isFile() && matches(entry.name.replace(/\.gz$/, ''))) {
      unlinkSync(join(dir, entry.name));
    }
  }
  if (removeEmpty && readdirSync(dir).length === 0) rmdirSync(dir);
}

function flygonAsset(name) {
  return /^flygon\.(?:html|css)$/.test(name)
    || /^flygon(?:-(?:view|worker|view-worker|input-context))?(?:-[a-f0-9]{64})?\.js$/.test(name)
    || /^flygon-(?:balanced|conditioning(?:-fast)?|config(?:-fast)?|dataset|dev|manifest|operant|refractory|release|view)(?:-[a-f0-9]{64})?\.json$/.test(name)
    || /^FLYGON[\w-]*\.md$/.test(name);
}

export function cleanNorthstarWeb(output) {
  const root = resolve(output);
  const home = join(root, 'index.html');
  const player = join(root, 'player.html');
  if (!info(root)?.isDirectory() || realpathSync(root) === realpathSync(new URL('../web-client/', import.meta.url))
      || !info(home)?.isFile() || !info(player)?.isFile()) {
    throw new Error('Expected a staged Northstar web root with index.html and player.html');
  }
  const game = readFileSync(player, 'utf8');
  if (!readFileSync(home, 'utf8').includes('/northstar/home.js') || !game.includes('id="game-client"')) {
    throw new Error('Expected a staged Northstar web root with index.html and player.html');
  }

  // Restaging may reuse a pre-versioned player. Keep its direct imports.
  removeFiles(root, name => flygonAsset(name) && !game.includes(name));
  removeFiles(join(root, 'flygon'),
    name => /^crystal_flygon(?:_bg|-[a-f0-9]{64})?\.(?:js|wasm)$/.test(name), true);
  const northstar = join(root, 'northstar');
  if (!info(northstar)?.isDirectory()) return;
  removeFiles(northstar, name => name === 'guide.pdf' || name === 'dex-sounds.js');
  for (const app of ['atlas', 'studio']) {
    removeFiles(join(northstar, app), name => name === 'index.html', true);
  }
}

if (import.meta.main) {
  if (process.argv.length !== 3) throw new Error('Usage: node tools/clean-northstar-web.mjs WEB_DIRECTORY');
  cleanNorthstarWeb(process.argv[2]);
}
