// Explicit production inputs. A new file under web-client must not become
// public simply because its name ends in .js or .css.
import { copyFile, lstat, mkdir, readFile } from 'node:fs/promises';
import { existsSync } from 'node:fs';
import { join } from 'node:path';
import { createHash } from 'node:crypto';
import { publishAgentGuide } from './stage-northstar-agent.mjs';

export const playerAssets = [
  'asset-progress.js', 'audio-unlock.js', 'audio-worker-client.js', 'browser-session.js',
  'game-gestures.js', 'gamepad-controls.js', 'link-club.js', 'player-customization.js',
  'player-display.js', 'player-safety.js', 'save-management.js', 'server-clock.js', 'session-controls.js',
  'social-chat.js', 'touch-controls.js', 'view-navigation.js', 'view-preference.js',
  'view-toggle.js', 'webmcp.js', 'whisper.js',
  'loading-progress.css', 'mobile-player.css', 'northstar-player.css', 'player-customization.css',
  'player-display.css', 'save-management.css', 'social-chat.css', 'view-navigation.css',
];
// Keep the release allowlist independent of URLs supplied by a staged page.
const overworldMaps = [
  ...Array.from({ length: 20 }, (_, i) => 'route-' + (i + 1)),
  'bemidji', 'bemidji-layered-fen', 'bemidji-northwoods', 'bemidji-tall-tale-trail',
  'boundary-preserve', 'boundary-waters', 'brainerd', 'detroit-lakes', 'detroit-lakes-approach',
  'devils-kettle', 'duluth', 'ely', 'ely-shore-pass', 'fairgrounds', 'former-shores',
  'grand-marais', 'grand-rapids', 'international-falls', 'lake-itasca', 'leech-lake',
  'lower-woods', 'mankato', 'marais-cedar-approach', 'mille-lacs', 'minneapolis',
  'mississippi-confluence', 'moorhead', 'prairie-field-margin', 'preserve-pine-entry',
  'rainy-river-icefields', 'rochester', 'st-cloud', 'st-paul', 'staples-rail-junction',
  'upstream-woods', 'winona', 'winona-river-mouth',
];
export const shellAssets = [
  'northstar/companion.css', 'northstar/home.css', 'northstar/home.js', 'northstar/lake.js',
  'northstar/cry.js', 'northstar/sounds.js',
  'explorer/index.html', 'explorer/explorer.css', 'explorer/explorer.js',
  'explorer/guide.js', 'explorer/guide.css', 'explorer/world-audit.js',
];
const previewGuideAssets = [
  'explorer/manifest.json', 'explorer/trainers.json', 'explorer/trainer-portraits.png', 'explorer/trainer-teams.png',
  ...overworldMaps.flatMap(id => [
    'explorer/' + id + '-day.png', 'explorer/' + id + '-night.png',
  ]),
];

// Only the deliberate native-export artifact types may enter production.
// Every image is bound to the manifest, every index to the same release pack.
export async function verifyWorldGuide(root, plan, expectedSource) {
  const read = async file => {
    const path = join(root, file);
    const info = await lstat(path);
    if (!info.isFile() || !info.size) throw new Error('Invalid world guide asset: ' + file);
    return readFile(path);
  };
  const json = async file => JSON.parse(await read(file));
  const digest = /^[a-f0-9]{64}$/;
  const verifyHash = async (file, expected) => {
    if (!digest.test(expected) || createHash('sha256').update(await read(file)).digest('hex') !== expected)
      throw new Error('World guide asset hash mismatch: ' + file);
  };
  const manifest = await json('manifest.json');
  const c = manifest.capture;
  if (!/^[a-f0-9]{40}$/.test(c.source) || (expectedSource && c.source !== expectedSource)
      || c.packSha256 !== plan.hosted || c.contentSha256 !== plan.content
      || c.hostedVersion !== plan.version || c.hostedEdition !== plan.edition)
    throw new Error('World guide does not match the staged release source and pack');
  const files = ['manifest.json', 'trainers.json', 'world-audit.json', 'trainer-portraits.png', 'trainer-teams.png'];
  const sections = new Map(), ids = new Set();
  for (const view of manifest.maps) {
    if (!/^[a-z0-9-]+$/.test(view.id) || ids.has(view.id)) throw new Error('Invalid or repeated world view');
    ids.add(view.id);
    for (const section of view.sections) {
      if (sections.has(section.map)) throw new Error('Repeated world section ' + section.map);
      sections.set(section.map, view.id);
    }
    for (const hour of ['day','night']) {
      const expected = view.id + '-' + hour + '.png';
      if (view[hour]?.file !== expected) throw new Error('Unexpected world image name');
      await verifyHash(expected,view[hour].sha256);
      files.push(expected);
    }
  }
  for (let number = 1; number <= 20; number++) {
    if (!manifest.maps.some(view => view.id === 'route-' + number && view.route === number && view.sections.length))
      throw new Error('Missing numbered route ' + number);
  }
  for (const view of manifest.maps) for (const exit of view.exits)
    if (!ids.has(exit.to)) throw new Error('Unmapped world exit: ' + exit.to);
  const trainerIndex = await json('trainers.json'), audit = await json('world-audit.json');
  for (const index of [trainerIndex,audit]) {
    if (index.schema !== 1 || index.source !== c.source || index.packSha256 !== c.packSha256
      || index.contentSha256 !== c.contentSha256 || index.edition !== c.hostedEdition || index.version !== c.hostedVersion)
      throw new Error('Mixed world guide release');
  }
  await verifyHash('trainer-portraits.png', trainerIndex.portraitSha256);
  await verifyHash('trainer-teams.png', trainerIndex.teamSha256);
  const covered = new Set();
  const totals = {mapSections:0,objects:0,dialogueLabels:0,scripts:0,storySteps:0,triggers:0,doors:0};
  for (const room of audit.maps) {
    if (covered.has(room.id) || sections.get(room.id) !== room.view) throw new Error('Invalid audit room ' + room.id);
    covered.add(room.id);
    totals.mapSections++;
    totals.objects += room.objects.length;
    totals.dialogueLabels += Object.keys(room.dialogue).length;
    totals.scripts += Object.keys(room.scripts).length;
    totals.storySteps += Object.values(room.scripts).reduce((n,steps)=>n+steps.length,0);
    totals.triggers += room.triggers.length;
    totals.doors += room.doors.length;
    for (const door of room.doors) if (door.toView && !ids.has(door.toView)) throw new Error('Unmapped audit door');
  }
  if (covered.size !== sections.size || Object.entries(totals).some(([name,count])=>audit.coverage[name]!==count))
    throw new Error('Incomplete world audit');
  if (audit.coverage.unresolvedDialogueLabels) throw new Error('Unresolved guide dialogue');
  const rooms = new Map(audit.maps.map(room => [room.id,room]));
  const trainers = new Set();
  for (const post of trainerIndex.posts) {
    if (trainers.has(post.id) || sections.get(post.section) !== post.view
        || !rooms.get(post.section)?.objects.some(o => o.script === post.object && o.x === post.x && o.y === post.y)
        || !trainerIndex.portraits.includes(post.portrait)
        || !post.teams.length || post.teams.some(team => !team.members.length || team.members.some(mon =>
          !Object.hasOwn(trainerIndex.dex,mon.species) || !(mon.low >= 1 && mon.low <= mon.high && mon.high <= 100))))
      throw new Error('Unmatched world trainer ' + post.id);
    trainers.add(post.id);
  }
  if (!trainers.size || audit.maps.some(room => room.objects.some(actor => actor.kind === 'OBJECTTYPE_TRAINER'
      && !trainerIndex.posts.some(post => post.section === room.id && post.object === actor.script))))
    throw new Error('Incomplete trainer guide');
  return files;
}

export async function stageClient(output, production, guideDir = process.env.NORTHSTAR_MAP_DIR, plan) {
  await mkdir(join(output, 'northstar'), { recursive: true });
  await mkdir(join(output, 'explorer'), { recursive: true });
  const files = [...shellAssets];
  if (!guideDir && production) throw new Error("Production requires the freshly exported NORTHSTAR_MAP_DIR");
  if (!guideDir) files.push(...previewGuideAssets);
  if (production) {
    // A re-staged, versioned player already owns its JS and worker pair.
    if (!existsSync(join(output, 'renderer-bundles.json'))) {
      files.push(...playerAssets, 'renderer-bundle.js', 'audio-worker.js');
    }
  } else {
    // Local previews stage their own renderer, including optional 3D workers.
    files.push('audio-unlock.js');
  }
  if (guideDir) {
    plan ??= JSON.parse(await readFile(new URL('./northstar-release.json', import.meta.url)));
    for (const file of await verifyWorldGuide(guideDir,plan,process.env.NORTHSTAR_MAP_SOURCE))
      await copyFile(join(guideDir,file),join(output,'explorer',file));
    await publishAgentGuide(output,guideDir);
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
