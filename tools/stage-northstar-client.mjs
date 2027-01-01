// Explicit production inputs. A new file under web-client must not become
// public simply because its name ends in .js or .css.
import { copyFile, lstat, mkdir, readFile, writeFile } from 'node:fs/promises';
import { existsSync } from 'node:fs';
import { join } from 'node:path';
import { createHash } from 'node:crypto';
import { publishAgentGuide } from './stage-northstar-agent.mjs';
import { checkedOverview } from '../web-client/explorer/overview3d.js';

export const playerAssets = [
  'asset-progress.js', 'audio-unlock.js', 'audio-worker-client.js', 'browser-session.js',
  'game-gestures.js', 'gamepad-controls.js', 'link-club.js', 'player-customization.js',
  'player-display.js', 'player-safety.js', 'save-management.js', 'server-clock.js', 'session-controls.js',
  'social-chat.js', 'touch-controls.js', 'webmcp.js', 'whisper.js',
  'loading-progress.css', 'mobile-player.css', 'northstar-player.css', 'player-customization.css',
  'player-display.css', 'save-management.css', 'social-chat.css',
];
// Versioned in dependency order by version-browser-bundle.sh. Their public
// names are checked against the player and each importing module at release.
export const versionedClients = [
  'cpu-worker-lifecycle', 'cpu-worker-pool', 'terrain-worker-client',
  'terrain-worker-bridge', 'actor-worker-bridge', 'cpu-worker-policy', 'gpu-shaders',
  'view-preference', 'view-toggle', 'view-navigation',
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
  'explorer/dex-habitats.js', 'explorer/dex-habitats.css',
  'explorer/guide.js', 'explorer/overview3d.js', 'explorer/guide.css', 'explorer/world-audit.js', 'explorer/atlas.js', 'explorer/habitats.js',
];
const previewGuideAssets = [
  'explorer/manifest.json', 'explorer/trainers.json', 'explorer/trainer-portraits.png', 'explorer/trainer-teams.png',
  ...overworldMaps.flatMap(id => [
    'explorer/' + id + '-day.png', 'explorer/' + id + '-night.png',
  ]),
];

// Composite sections are full native rectangles. A view may have transparent
// negative space between staggered sections, but no source cell may be clipped,
// double-owned, or shifted into arbitrary padding beyond the authored extent.
export function verifyWorldViewExtent(view) {
  const positive=n=>Number.isSafeInteger(n)&&n>0;
  const coordinate=n=>Number.isSafeInteger(n)&&n>=0;
  if (!positive(view.width)||!positive(view.height)||!Array.isArray(view.sections)||!view.sections.length)
    throw new Error('Invalid world view extent: '+view.id);
  const parts=view.sections;
  for (const [i,p] of parts.entries()) {
    if (!p||!positive(p.width)||!positive(p.height)||!coordinate(p.x)||!coordinate(p.y)||
        p.x>view.width-p.width||p.y>view.height-p.height)
      throw new Error('World section outside view: '+view.id+'/'+p?.map);
    if (parts.slice(0,i).some(q=>p.x<q.x+q.width&&q.x<p.x+p.width&&p.y<q.y+q.height&&q.y<p.y+p.height))
      throw new Error('Overlapping world sections: '+view.id+'/'+p.map);
  }
  if (Math.min(...parts.map(p=>p.x))!==0||Math.min(...parts.map(p=>p.y))!==0||
      Math.max(...parts.map(p=>p.x+p.width))!==view.width||Math.max(...parts.map(p=>p.y+p.height))!==view.height)
    throw new Error('World section extent mismatch: '+view.id);
}

// Only the deliberate native-export artifact types may enter production.
// Every image is bound to the manifest, every index to the same release pack.
export async function verifyWorldGuide(root, plan, expectedSource, includeNativeOverview=process.env.NORTHSTAR_MAP_3D==="1") {
  const read = async file => {
    const path = join(root, file);
    const info = await lstat(path);
    if (!info.isFile() || !info.size) throw new Error('Invalid world guide asset: ' + file);
    return readFile(path);
  };
  const json = async file => JSON.parse(await read(file));
  const digest = /^[a-f0-9]{64}$/;
  const verifyHash = async (file, expected) => {
    const bytes = await read(file);
    if (!digest.test(expected) || createHash('sha256').update(bytes).digest('hex') !== expected)
      throw new Error('World guide asset hash mismatch: ' + file);
    return bytes;
  };
  const manifest = await json('manifest.json');
  const c = manifest.capture;
  if (!/^[a-f0-9]{40}$/.test(c.source) || (expectedSource && c.source !== expectedSource)
      || c.packSha256 !== plan.hosted || c.contentSha256 !== plan.content
      || c.hostedVersion !== plan.version || c.hostedEdition !== plan.edition)
    throw new Error('World guide does not match the staged release source and pack');
  const files = ['manifest.json', 'trainers.json', 'world-audit.json', 'trainer-portraits.png', 'trainer-teams.png'];
  const addressed=c.terrainAddressing==='sha256';
  if (addressed && c.tilePixels!==16) throw new Error('Invalid native world tile scale');
  const nameFor=(base,hash)=>base+(addressed?'-'+hash:'')+'.png';
  const periods=view=>view.snowPreview?['day','night','snow-day','snow-night']:['day','night'];
  const verifyDimensions=(bytes,view,file)=>{
    if (bytes.length<24 || bytes.readUInt32BE(0)!==0x89504e47 ||
        bytes.readUInt32BE(16)!==view.width*c.tilePixels ||
        bytes.readUInt32BE(20)!==view.height*c.tilePixels)
      throw new Error('World guide image dimensions mismatch: '+file);
  };
  // Native input stays private. The staged verifier reads the public atlas
  // which publishAgentGuide also compares byte-for-byte with that input.
  const atlas = existsSync(join(root,'review-input.json'))
    ? (await json('review-input.json')).atlas
    : (await json('../guide/v1/atlas.json')).sheet;
  for (const time of addressed?['day','night','snow-day','snow-night']:['day','night']) {
    const file = nameFor('atlas-'+time,atlas?.[time]);
    const bytes=await verifyHash(file,atlas?.[time]);
    if (addressed && (bytes.length<24 || bytes.readUInt32BE(0)!==0x89504e47 ||
        bytes.readUInt32BE(16)!==atlas.width || bytes.readUInt32BE(20)!==atlas.height))
      throw new Error('World atlas image dimensions mismatch: '+file);
    files.push(file);
  }
  const sections = new Map(), ids = new Set();
  for (const view of manifest.maps) {
    if (!/^[a-z0-9-]+$/.test(view.id) || ids.has(view.id)) throw new Error('Invalid or repeated world view');
    ids.add(view.id);
    // Old inert unit fixtures may omit geometry entirely. All real current
    // content-addressed manifests require full geometry, without exception.
    if (addressed || view.sections?.some(s=>s?.width!==undefined||s?.height!==undefined)) verifyWorldViewExtent(view);
    for (const section of view.sections) {
      if (sections.has(section.map)) throw new Error('Repeated world section ' + section.map);
      sections.set(section.map, view.id);
    }
    for (const hour of periods(view)) {
      const expected = nameFor(view.id+'-'+hour,view[hour]?.sha256);
      if (view[hour]?.file !== expected || !digest.test(view[hour]?.sha256)) throw new Error('Unexpected world image name');
      const bytes=await verifyHash(expected,view[hour].sha256);
      // Production captures always publish dimensions. Legacy mocked fixtures
      // omit them; current content-addressed releases cannot.
      if (addressed || Number.isInteger(view.width) && Number.isInteger(view.height)) verifyDimensions(bytes,view,expected);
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
  if (addressed) {
    const habitats=await json('encounters.json');
    if (habitats.schema!==1 || habitats.catalogSha256!==c.catalogSha256 ||
        habitats.source!==c.source || habitats.packSha256!==c.packSha256 ||
        habitats.contentSha256!==c.contentSha256 || habitats.edition!==c.hostedEdition ||
        habitats.version!==c.hostedVersion || Object.keys(habitats.rooms).length!==sections.size)
      throw new Error('Mixed or incomplete wild encounter release');
    for (const view of manifest.maps) for (const part of view.sections) {
      const room=habitats.rooms[part.map];
      if (!room || room.width!==part.width || room.height!==part.height ||
          room.rows?.length!==room.height || (room.snowRows && room.snowRows.length!==room.height) || !room.groups?.length || room.groups[0].methods?.length)
        throw new Error('Invalid habitat geometry: '+part.map);
      for (const row of [...room.rows,...(room.snowRows||[])]) {
        if (row.length!==room.width*2 || !/^[a-f0-9]+$/.test(row))
          throw new Error('Invalid habitat row: '+part.map);
        for(let i=0;i<row.length;i+=2) if (!room.groups[Number.parseInt(row.slice(i,i+2),16)])
          throw new Error('Missing habitat at '+part.map);
      }
      for (const group of room.groups) for (const method of group.methods) {
        if (!(method.chance>=0 && method.chance<=method.chanceOutOf) ||
            ![10,256].includes(method.chanceOutOf) || ![100,256].includes(method.weightOutOf) ||
            method.entries.some(mon=>!mon.species || !mon.name ||
              !(mon.weight>0 && mon.low>0 && mon.low<=mon.high)) ||
            method.entries.reduce((sum,mon)=>sum+mon.weight,0)>method.weightOutOf)
          throw new Error('Invalid native encounter probability: '+part.map);
      }
    }
    files.push('encounters.json');
  }
  for (const index of [trainerIndex,audit]) {
    if (index.schema !== 1 || index.source !== c.source || index.packSha256 !== c.packSha256
      || index.contentSha256 !== c.contentSha256 || index.edition !== c.hostedEdition || index.version !== c.hostedVersion)
      throw new Error('Mixed world guide release');
  }
  await verifyHash('trainer-portraits.png', trainerIndex.portraitSha256);
  await verifyHash('trainer-teams.png', trainerIndex.teamSha256);
  const motion = c.trainerMotion;
  if (motion?.schema !== 1 || motion.file !== 'trainer-entrance.png' || motion.columns !== 10
      || motion.cell !== 56 || motion.width !== 160 || !(motion.tickMs > 0)
      || !trainerIndex.portraits.every(id => motion.portraits.includes(id))
      || ![motion.introX,motion.exitX,motion.resultX].every(xs => xs?.length && xs.every(Number.isInteger)))
    throw new Error('Missing native opponent animation');
  await verifyHash(motion.file,motion.sha256);
  files.push(motion.file);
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
  for (const view of manifest.maps) {
    const actors = view.sections.flatMap(s => rooms.get(s.map).objects);
    const ids = actors.map(o => o.id);
    // The same external pack supports several runtime road layouts. A pack
    // hash alone cannot establish that the camera used the current posts.
    const sources = view.actors?.day?.sources;
    for (const actor of actors) {
      const source = sources?.[actor.id];
      if (!source || source.script !== actor.script || source.sprite !== actor.sprite
          || source.movement !== actor.movement
          || source.local[0] !== actor.localX || source.local[1] !== actor.localY)
        throw new Error('Native actor source mismatch ' + actor.id);
    }
    if (addressed) {
      const outdoor=view.sections.some(s=>s.map.startsWith('Mn') && ['TOWN','ROUTE','FOREST'].includes(rooms.get(s.map)?.environment));
      if (Boolean(view.snowPreview)!==outdoor) throw new Error('Missing coherent weather preview: '+view.id);
    }
    for (const time of periods(view)) {
      const layer = view.actors?.[time];
      const fail = () => { throw new Error('Invalid native actor layer for ' + view.id + ' ' + time); };
      if (layer?.schema !== 1 || layer.total !== ids.length || layer.visible !== layer.sprites.length) fail();
      const remaining = new Set(ids);
      for (const [id,reason] of Object.entries(layer.excluded)) {
        if (!remaining.delete(id) || !['not-loaded','runtime-hidden','occluded','no-rendered-sprite','connected-peer-only'].includes(reason)) fail();
      }
      const directions = ['down','left','up','right'];
      let atlasBottom = 0;
      const rect = box => Array.isArray(box) && box.length === 4 && box.every(Number.isInteger)
        && box[2] > 0 && box[3] > 0;
      const poses = sprite => {
        if (!directions.includes(sprite.facing)) fail();
        for (const dir of directions) {
          const frames = sprite.frames[dir];
          if (!frames?.length || !frames.every(r => rect(r) && r[0] >= 0 && r[1] >= 0 && r[0]+r[2] <= 1024)) fail();
          for (const r of frames) atlasBottom = Math.max(atlasBottom,r[1]+r[3]);
        }
      };
      for (const sprite of layer.sprites) {
        if (!remaining.delete(sprite.id) || !rect(sprite.bounds)
            || !Number.isInteger(sprite.x) || !Number.isInteger(sprite.y)
            || sprite.x < 0 || sprite.y < 0 || sprite.x >= view.width || sprite.y >= view.height) fail();
        poses(sprite);
      }
      if (remaining.size) fail();
      for (const [id,sprite] of Object.entries(layer.previews)) {
        if (!Object.hasOwn(layer.excluded,id)) fail();
        poses(sprite);
      }
      const hasFrames = layer.visible || Object.keys(layer.previews).length;
      for (const [kind,file,hash,needed] of [['actors',layer.file,layer.sha256,layer.visible],
          ['poses',layer.atlas,layer.atlasSha256,hasFrames]]) {
        if (!needed && file === null) continue;
        if (!needed || file !== nameFor(view.id+'-'+kind+'-'+time,hash)) fail();
        const bytes = await verifyHash(file,hash);
        if (bytes.length < 26 || bytes.readUInt32BE(0) !== 0x89504e47 || bytes[25] !== 6) fail();
        const width=bytes.readUInt32BE(16),height=bytes.readUInt32BE(20);
        if (kind === 'actors') {
          if (width !== view.width*c.tilePixels || height !== view.height*c.tilePixels) fail();
        } else if (width !== 1024 || height < atlasBottom) fail();
        files.push(file);
      }
    }
  }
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
  if(includeNativeOverview) {
    const sidecar=await json("overview3d.json");
    const native=checkedOverview(sidecar,manifest);
    if(!native) throw new Error("Native 3D Guide has incomplete or mismatched map coverage");
    for(const periods of Object.values(native)) for(const row of Object.values(periods)) {
      const bytes=await verifyHash(row.file,row.sha256);
      if(bytes.length<26 || bytes.readUInt32BE(0)!==0x89504e47 || bytes.readUInt32BE(4)!==0x0d0a1a0a || bytes.readUInt32BE(16)!==row.width || bytes.readUInt32BE(20)!==row.height || bytes[25]!==6) throw new Error("Native 3D Guide RGBA image registration mismatch: "+row.file);
      files.push(row.file);
    }
    files.push("overview3d.json");
  }
  return files;
}

// HTML is revalidated, but an edge or browser may still have the last
// release's scripts. Give the entire Guide module graph one cache key.
export async function guideRevision(guideDir) {
  const hash = createHash('sha256');
  hash.update(await readFile(new URL('./world-atlas.mjs', import.meta.url)));
  hash.update(await readFile(new URL('./northstar-story-route.mjs', import.meta.url)));
  for (const file of shellAssets) {
    hash.update(file).update(await readFile(new URL('../web-client/' + file, import.meta.url)));
  }
  if (guideDir) {
    for (const file of ['manifest.json', 'trainers.json', 'world-audit.json', 'review-input.json', ...(existsSync(join(guideDir,'encounters.json'))?['encounters.json']:[]), ...(process.env.NORTHSTAR_MAP_3D==='1'?['overview3d.json']:[])]) {
      hash.update(file).update(await readFile(join(guideDir, file)));
    }
  }
  return hash.digest('hex').slice(0, 20);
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
      files.push(...playerAssets, 'renderer-bundle.js', 'audio-worker.js',
        ...versionedClients.map(name => name + '.js'), 'view-navigation.css',
        'terrain-worker.js', 'actor-worker.js');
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
  const revision = await guideRevision(guideDir);
  for (const file of files) {
    const source = new URL('../web-client/' + file, import.meta.url);
    if (!(await lstat(source)).isFile()) throw new Error('Expected a regular client asset: ' + file);
    if (file.startsWith('explorer/') && /\.(html|js)$/.test(file)) {
      const text = await readFile(source, 'utf8');
      const links = /((?:src=|href=|from )["'](?:\.\/)?(?:explorer\.(?:js|css)|guide\.(?:js|css)|atlas\.js|world-audit\.js|habitats\.js|overview3d\.js|manifest\.json))(?=["'])/g;
      await writeFile(join(output, file), text.replace(links, '$1?v=' + revision));
    } else {
      await copyFile(source, join(output, file));
    }
  }
}

if (import.meta.main) {
  if (process.argv.length !== 3) throw new Error('Usage: node tools/stage-northstar-client.mjs WEB_DIRECTORY');
  await stageClient(process.argv[2], process.env.CRYSTAL_NORTHSTAR_RELEASE === '1');
}
