// Presentation of release-bound runtime data. No campaign simulation or
// inferred dialogue/flags are generated in the browser.
import { guideAsset, guideAction, guideHref, trainerName } from './guide.js';
const byId = id => document.getElementById(id);
const el = (tag, text, cls) => {
  const node = document.createElement(tag);
  if (text != null) node.textContent = text;
  if (cls) node.className = cls;
  return node;
};
const readable = name => String(name ?? '').replace(/^OBJECTTYPE_/, '').replaceAll('_', ' ');
const textOf = value => typeof value === 'string' ? value :
  value == null ? '' : Array.isArray(value) ? value.map(textOf).join(' · ') :
  typeof value === 'object' ? Object.entries(value).map(([k,v]) => readable(k) + ': ' + textOf(v)).join(' · ') : String(value);
const normalize = text => String(text ?? '').normalize('NFKD').replace(/[\u0300-\u036f]/g,'').toLocaleLowerCase().replaceAll('_',' ');
const hasPosition = record => Number.isFinite(record?.x) && Number.isFinite(record?.y);

function tradeOffer(trade) {
  const offer = el('dl', null, 'trade-offer');
  offer.append(el('dt','You give'), el('dd',readable(trade.playerGives)),
    el('dt','You receive'), el('dd',readable(trade.playerReceives)));
  return offer;
}

export async function loadWorldAudit(capture, maps, navigate, focus, trainerGuide) {
  const results = byId('audit-results');
  const details = byId('audit-detail');
  const search = byId('audit-search');
  const mode = byId('audit-mode');
  const world = byId('audit-world');
  const response = await fetch(guideAsset('world-audit.json'));
  if (!response.ok) throw new Error('Missing world audit');
  const data = await response.json();
  for (const [key, expected] of Object.entries({source:capture.source, packSha256:capture.packSha256,
    contentSha256:capture.contentSha256, edition:capture.hostedEdition, version:capture.hostedVersion})) {
    if (data[key] !== expected) throw new Error('World audit mismatch: ' + key);
  }
  const byView = new Map(maps.map(m => [m.id,m]));
  if (data.schema !== 1 || !Array.isArray(data.maps) || data.maps.some(room => !byView.has(room.view))) throw new Error('Incomplete world audit');
  // The manifest locates pins. Only the matching audited source tile identifies
  // the physical return warp, especially for multiple buildings on one route.
  for (const room of data.maps) {
    const view = byView.get(room.view);
    if (!view.generatedRoom) continue;
    for (const door of room.doors || []) {
      if (door.arrivalOnly) continue;
      const exit = view.exits.find(e => e.x === door.x && e.y === door.y && e.to === door.toView);
      if (!exit) continue;
      if (door.dynamic) exit.dynamic = true;
      else if (Number.isFinite(door.toX) && Number.isFinite(door.toY)) {
        exit.toX = door.toX;
        exit.toY = door.toY;
      }
    }
  }
  const rooms = new Map(data.maps.map(m => [m.id,m]));
  const title = id => byView.get(id)?.name || id;
  const flagIndex = data.flags || {};
  let activeView, selection, period, stopAnimation;
  const snapshot = view => byView.get(view)?.actors?.[period] ?? byView.get(view)?.actors?.[period?.replace("snow-","")];
  const sprite = r => snapshot(r.room.view)?.sprites.find(a => a.id === r.id);
  // Runtime movement may displace a visible sprite from its authored spawn.
  const locationOf = record => (record?.kind === 'NPCs' && sprite(record)) || record;
  const hiddenReasons = {
    'connected-peer-only':'A real connected link partner appears here during a live session; no static trainer.',
    'runtime-hidden':'Hidden by the initial story state or schedule.',
    'not-loaded':'Not loaded in this snapshot.',
    'occluded':'Obscured by scenery in this snapshot.',
    'no-rendered-sprite':'No field sprite rendered for this object.',
  };
  const trainer = r => r?.kind === 'NPCs' && trainerGuide()?.forActor(r.room.id, r.payload);
  function display(r) {
    if (!r) return '';
    const post = trainer(r);
    if (post) return trainerName(post);
    if (r.kind !== 'NPCs' && r.kind !== 'Events') return r.label;
    if (r.payload?.toView) return (r.payload.kind === 'walk over' ? 'Trail → ' : 'Door → ') + title(r.payload.toView);
    const role = r.kind==='NPCs' && /_NPC\d+$/i.test(r.label) && r.source?.startsWith(r.room.id)
      ? r.source.slice(r.room.id.length) : '';
    return readable((role || r.label).replace(/^MN_[A-Z0-9]+_|^Mn(?:R\d+|[A-Z]{2}(?=[A-Z]))?/,''))
      .replace(/([a-z])([A-Z])/g,'$1 $2').toLowerCase().replace(/\b\w/g,c=>c.toUpperCase());
  }
  // Keep old script keys in links and indices. Use the exported actor or
  // room name for entries whose original keys still name an organization.
  function scriptCaption(room, key) {
    if (!key || !/FourH|Grain_?Exchange|Boat_?Club/i.test(key)) return key;
    const actor = room.objects?.find(o => o.name && o.script && key.startsWith(o.script));
    const prefix = actor?.script || room.id;
    if (!key.startsWith(prefix)) return key;
    const suffix = key.slice(prefix.length).replace(/^Visit0/, 'Return visit').replace(/Text$/, ' Dialogue');
    return [actor?.name || title(room.view), readable(suffix).trim()].filter(Boolean).join(' · ');
  }
  function entry(room, kind, id, label, content, x, y, source, payload) {
    if (label === source) label = scriptCaption(room, source);
    return {room,kind,id,label,content,x,y,source,payload};
  }
  const records = data.maps.flatMap(room => [
    ...(room.objects || []).map(o => entry(room,'NPCs',o.id,o.name || o.label || o.script,
      [o.label,o.script,o.sprite,o.visibilityFlag,...(o.trade ? ['trade','trader',textOf(o.trade)] : [])],o.x,o.y,o.script,o)),
    ...(room.triggers || []).map((t,i) => entry(room,'Events',room.id+':trigger:'+i,t.script || t.kind,
      [t.kind,t.scene],t.x,t.y,t.script,t)),
    ...(room.doors || []).flatMap((d,i) => d.arrivalOnly || d.walkTrigger != null ? [] : [entry(room,'Events',room.id+':door:'+i,
      'Door → '+title(d.toView || d.toMap),[d.toMap,d.targetWarp],d.x,d.y,null,d)]),
    ...Object.entries(room.dialogue || {}).map(([label,text]) => entry(room,'Dialogue',room.id+':text:'+label,label,[text],null,null,label)),
    ...Object.entries(room.scripts || {}).map(([label, steps]) => entry(room,'Story',room.id+':script:'+label,label,steps.map(textOf),null,null,label)),
  ]);
  for (const [flag, uses] of Object.entries(flagIndex)) {
    for (const mapId of new Set(uses.map(use => use.map))) {
      const room = rooms.get(mapId);
      if (room) records.push(entry(room,'Flags',mapId+':flag:'+flag,flag,uses.map(textOf),null,null,flag,uses));
    }
  }
  const recById = new Map(records.map(r => [r.id,r]));
  const scriptId = (room,name) => room.id+':script:'+name;
  const recordIndex = new Map();
  const recordsByRoom = new Map();
  const recordsByView = new Map();
  for (const record of records) {
    if (!recordsByRoom.has(record.room.id)) recordsByRoom.set(record.room.id,[]);
    if (!recordsByView.has(record.room.view)) recordsByView.set(record.room.view,[]);
    recordsByRoom.get(record.room.id).push(record);
    recordsByView.get(record.room.view).push(record);
  }
  // Link text to actual script calls and actors/triggers to the scripts
  // they can reach. Conditional branches remain separately labelled.
  for (const room of rooms.values()) {
    const anchors = (recordsByRoom.get(room.id)||[]).filter(r => hasPosition(r) && r.source);
    const callers = new Map(), texts = new Map();
    for (const [name, steps] of Object.entries(room.scripts || {})) {
      for (const step of steps) {
        const labels = step.kind === 'dialogue' ? [step.label] : step.kind === 'battle' ?
          [step.seenText, step.winText, step.lossText] : [];
        for (const label of labels.filter(Boolean)) {
          if (!texts.has(label)) texts.set(label,new Set());
          texts.get(label).add(name);
        }
      }
    }
    for (const anchor of anchors) {
      const visited = new Set(), todo = [anchor.source];
      for (let i=0; i<todo.length; i++) {
        const name = todo[i];
        if (visited.has(name)) continue;
        visited.add(name);
        if (!callers.has(name)) callers.set(name,new Set());
        callers.get(name).add(anchor);
        for (const step of room.scripts?.[name] || []) {
          if (step.kind === 'branch' && step.target && room.scripts?.[step.target]) todo.push(step.target);
          if (step.kind === 'battle' && step.callback && room.scripts?.[step.callback]) todo.push(step.callback);
        }
      }
    }
    recordIndex.set(room.id,{callers,texts});
  }
  function sources(record) {
    const idx = recordIndex.get(record.room.id);
    if (!idx) return [];
    if (record.kind === 'Dialogue') {
      return [...(idx.texts.get(record.source) || [])].map(script => recById.get(scriptId(record.room,script))).filter(Boolean);
    }
    return [...(idx.callers.get(record.source) || [])].filter(r => r !== record);
  }
  for (const record of records) {
    const linked = sources(record);
    const positions = linked.flatMap(r => hasPosition(r) ? [r] : sources(r).filter(hasPosition));
    record.search = normalize([record.label,record.source,record.room.id,title(record.room.view),...record.content.map(textOf),...linked.map(r => r.label),...positions.flatMap(r => [r.label,...r.content])].join(' '));
    const unique = new Map(positions.map(p => [p.x+','+p.y,p]));
    if (!hasPosition(record) && unique.size === 1) {
      const p = unique.values().next().value;
      record.x = p.x; record.y = p.y;
    }
  }
  function link(label, target, cls='audit-link') {
    const button = el('a',label,cls);
    guideAction(button,guideHref(target.room.view,{guide:'audit',audit:target.id}),
      () => navigate(target.room.view,target.id));
    return button;
  }
  function textBlock(heading,text) {
    details.append(el('h4',heading), el('p',textOf(text),'audit-text'));
  }
  function showSources(record) {
    const related = sources(record);
    if (!related.length) return;
    const list = el('div',null,'audit-related');
    list.append(el('h4',record.kind === 'Dialogue' ? 'Used by scripts' : 'Map triggers & NPCs'));
    for (const source of related) list.append(link(source.label,source));
    details.append(list);
  }
  function flagReferences(flag, current) {
    const box = el('div',null,'audit-flag-graph');
    for (const use of flagIndex[flag] || []) {
      const target = recById.get(use.map+':script:'+use.script);
      if (!target || target.id === current?.id) continue;
      box.append(link((use.action || 'Uses')+' · '+title(use.view)+' · '+target.label,target));
    }
    if (!box.childElementCount) box.append(el('p','No other indexed references.'));
    return box;
  }
  function flagName(flag) {
    return flag === 'ENGINE_FOGBADGE' ? 'the Capitol Badge' : flag;
  }
  function branchTitle(s) {
    const p = s.predicate;
    const yes = s.condition === 'true / yes';
    if (p && (yes || s.condition === 'false / no')) {
      if (p.kind === 'reward') return yes ? 'If you received ' + p.item : 'If you couldn’t carry ' + p.item;
      if (p.kind === 'item gate') return (yes ? 'If you have ' : 'If you don’t have ') + p.item;
      if (p.kind === 'flag') return (yes ? 'With ' : 'Without ') + flagName(p.flag);
    }
    return readable(s.branch) + (s.condition ? ' · ' + textOf(s.condition) : '');
  }
  function story(record, name) {
    const steps = record.room.scripts?.[name] || [];
    if (!steps.length) {
      textBlock('Script',scriptCaption(record.room,name)+' · no indexed dialogue or story actions');
      return;
    }
    const list = el('ol',null,'audit-steps');
    for (const s of steps) {
      const row = el('li',null,'story-'+String(s.kind).replace(/[^a-z-]/gi,''));
      row.append(el('small',(s.at != null ? '#'+s.at+' · ' : '')+(s.kind === 'branch' ? 'Branch' : readable(s.kind)),'step-kind'));
      if (s.kind === 'dialogue') {
        row.append(el('p',textOf(record.room.dialogue?.[s.label] ?? '[unresolved text]').replace(/\s+/g,' '),'audit-text'));
        const target = recById.get(record.room.id+':text:'+s.label);
        if (target) row.append(link(target.label,target));
      } else if (s.kind === 'branch') {
        const heading = branchTitle(s);
        row.append(el('strong',heading));
        if (s.predicate && heading.startsWith('conditional')) row.append(el('p',s.predicate.trade ? 'Trade result' : textOf(s.predicate),'audit-text'));
        if (s.branch === 'conditional' && !s.predicate) row.append(el('p','Depends on the previous script result.','audit-text'));
        const target = recById.get(scriptId(record.room,s.target));
        const label = '→ '+(target?.label || s.target || 'Unresolved target');
        if (target) row.append(link(label,target,'audit-link branch-link'));
        else row.append(el('p',label+(s.targetScope ? ' · '+s.targetScope : '')));
      } else if (s.trade) {
        if (record.payload?.trade?.id !== s.trade.id) row.append(tradeOffer(s.trade));
        row.append(el('p','Original Trainer · '+s.trade.trader+' · Nickname · '+s.trade.nickname));
      } else if (s.kind === 'item gate') {
        row.append(el('strong','Check your Pack for ' + readable(s.item)));
      } else if (s.kind === 'reward') {
        row.append(el('strong',readable(s.item) + ' × ' + s.quantity));
      } else if (s.kind === 'flag') {
        const action = s.action === 'requires/checks' ? 'Check for' : s.action || 'Uses';
        row.append(el('strong',action+' '+flagName(s.flag)));
        const references = el('details');
        references.append(el('summary','Related events · '+s.flag),flagReferences(s.flag,record));
        row.append(references);
      } else if (s.kind === 'battle') {
        row.append(el('strong',[s.trainerClass,s.trainerName,s.trainer].filter(Boolean).join(' · ')));
        if (s.teams?.length) {
          const examples = el('details');
          examples.append(el('summary','Show battle samples'));
          for (const team of s.teams) {
            examples.append(el('small',textOf(team.sample) + (team.dynamic ? ' · Dynamic team sample' : ''),'step-kind'));
            examples.append(el('p',team.members.map(m => textOf(m.species)+' · Lv. '+m.level).join(' / '),'audit-text'));
          }
          row.append(examples);
        }
        for (const [kind,label] of [['Before battle',s.seenText],['Victory',s.winText],['Defeat',s.lossText]]) {
          if (!label) continue;
          row.append(el('small',kind,'step-kind'));
          const target = recById.get(record.room.id+':text:'+label);
          row.append(el('p',textOf(record.room.dialogue?.[label] ?? label),'audit-text'));
          if (target) row.append(link(target.label,target));
        }
        if (s.callback) {
          const target = recById.get(scriptId(record.room,s.callback));
          row.append(target ? link('After battle → '+target.label,target) : el('p','After battle → '+s.callback,'audit-text'));
        }
        if (s.defeatFlag) {
          const references = el('details');
          references.append(el('summary','Defeat flag · '+s.defeatFlag),flagReferences(s.defeatFlag,record));
          row.append(references);
        }
      } else {
        for (const [key,val] of Object.entries(s)) {
          if (!['at','kind'].includes(key) && val != null) row.append(el('p',readable(key)+': '+textOf(val),'audit-text'));
        }
      }
      list.append(row);
    }
    details.append(list);
  }
  function show(record) {
    stopAnimation?.();
    stopAnimation = null;
    selection = record?.id;
    details.replaceChildren();
    byId('finder').hidden = Boolean(record);
    if (!record) return;
    const head = el('div',null,'audit-detail-head');
    const close = el('button','×','audit-close');
    close.type = 'button';
    close.setAttribute('aria-label','Back to map list');
    close.onclick = () => navigate(record.room.view,'');
    head.append(el('h3',display(record)),close);
    details.append(head);
    const post = trainer(record);
    const actor = sprite(record);
    const info = el('div',null,'audit-location');
    info.append(el('span',title(record.room.view)));
    const position = locationOf(record);
    if (hasPosition(position)) {
      const locate = el('button','Locate · '+position.x+', '+position.y,'locate');
      locate.onclick = () => focus(position.x+.5,position.y+.5);
      info.append(locate);
    }
    details.append(info);
    if (record.kind === 'Dialogue') {
      textBlock('Dialogue',record.content[0]);
      showSources(record);
      return;
    }
    if (record.kind === 'Story') {
      showSources(record);
      story(record,record.source);
      return;
    }
    if (record.kind === 'Flags') {
      details.append(el('h4','Reads & writes'),flagReferences(record.source,record));
      return;
    }
    if (record.kind === 'NPCs') {
      const layer = snapshot(activeView);
      const preview = actor || layer?.previews?.[record.id];
      if (!actor) {
        const reason = layer?.excluded?.[record.id];
        const fallback = layer ? 'Not visible in this snapshot.' : 'No overworld art in this export.';
        details.append(el('p',hiddenReasons[reason] || fallback));
      }
      if (layer && !preview) details.append(el('p','Field sprite unavailable.'));
      // Scripted encounters can have a native opponent without a team card.
      const opponent = post ?? (record.payload.portrait ? record.payload : null);
      stopAnimation = inspectArt(details,layer,preview,opponent,trainerGuide(),capture.trainerMotion);
    }
    if (post) {
      const card = el('section');
      card.id = 'trainer-card';
      trainerGuide().showCard(post,card);
      details.append(card);
    }
    if (record.payload?.dynamic) details.append(el('p','The destination is selected during play.'));
    else if (record.payload?.toView && byView.has(record.payload.toView)) {
      const {toView,toX,toY} = record.payload;
      const door = el('a','Enter '+title(toView),'audit-link locate');
      guideAction(door,guideHref(toView,{x:toX+.5,y:toY+.5,z:2}),()=>navigate(toView,'',{x:toX,y:toY}));
      details.append(door);
    }
    // Show the exchange once. Its spoken pitch stays in the dialogue drawer.
    const trade = record.payload?.trade;
    if (trade) details.append(el('h4','Pokémon trade · Once per save'),tradeOffer(trade));
    // Follow only unconditional transfers. Never guess the player's flags.
    const seen = new Set();
    let script = trade ? null : record.source;
    while (script && !seen.has(script)) {
      seen.add(script);
      const steps = record.room.scripts?.[script] || [];
      const line = steps.find(s => s.kind === 'dialogue' || s.kind === 'battle');
      if (line) {
        const text = record.room.dialogue?.[line.label || line.seenText];
        if (text) details.append(el('blockquote',textOf(text).replace(/\s+/g,' ')));
        break;
      }
      script = steps.find(s=>s.kind==='branch' && s.branch==='transfer')?.target;
    }
    const more = el('details');
    more.append(el('summary','Dialogue, conditions & story'));
    if (record.kind==='NPCs') {
      const obj=record.payload;
      const fields=[
        ['Object',record.id],['Script',scriptCaption(record.room,record.source)],['Source sprite',obj.sprite],
        ['Field design',(actor || snapshot(activeView)?.previews?.[record.id])?.design],
        ['Spawn in room',obj.localX+', '+obj.localY],['Movement',obj.movement],['Visibility flag',obj.visibilityFlag],
        ['Trainer',post?.id],['Battle front',post?.portrait ?? obj.portrait],
        ['Sight range',obj.sightRange || null],
      ];
      const properties=el('dl');
      for (const [label,value] of fields) {
        if (value!=null) properties.append(el('dt',label),el('dd',value));
      }
      more.append(properties);
    } else {
      more.append(el('p',[record.id,...record.content].filter(Boolean).map(textOf).join(' · '),'audit-text'));
    }
    if (record.source) {
      const last = details.lastChild;
      story(record,record.source);
      while (last.nextSibling) more.append(last.nextSibling);
    }
    details.append(more);
  }
  function refresh() {
    const q = normalize(search.value.trim()).split(/\s+/).filter(Boolean);
    const kind = mode.value;
    const all = world.checked;
    const local = !q.length && !all && kind === 'All';
    byId('places-panel').hidden = !local;
    const filtered = (all ? records : recordsByView.get(activeView)||[]).filter(r => {
      if (local) return r.kind === 'NPCs' && (!snapshot(activeView) || sprite(r));
      if (kind==='Trainers' ? !trainer(r) : kind!=='All' && r.kind!==kind) return false;
      return q.every(word => r.search.includes(word) || (r.kind==='NPCs' && normalize(display(r)).includes(word)));
    });
    results.replaceChildren();
    byId('audit-count').textContent = local ? 'On this map · '+filtered.length : filtered.length+' matches · '+(all?'All locations':'This location');
    const excluded = local && Object.keys(snapshot(activeView)?.excluded || {}).length;
    if (excluded) {
      const hidden = el('button',excluded+' hidden · View all','hidden-actors');
      hidden.onclick = () => { mode.value='NPCs'; refresh(); mode.focus(); };
      byId('audit-count').append(hidden);
    }
    if (!filtered.length) { results.append(el('p',local ? 'No people visible at this time.' : 'No matches. Try another word or category.')); return; }
    let shown = 0;
    function appendPage() {
      results.querySelector('.audit-more')?.remove();
      const page = document.createDocumentFragment();
      for (const r of filtered.slice(shown,shown+100)) {
        const button = link(display(r),r);
        const post = trainer(r);
        const a = sprite(r) || snapshot(r.room.view)?.previews?.[r.id];
        const frame = a?.frames?.[a.facing]?.[0] ?? a?.frames?.down?.[0];
        if (frame) button.prepend(crop(snapshot(r.room.view).atlas,frame,2));
        if (r.kind==='NPCs' && snapshot(r.room.view) && !sprite(r)) button.append(el('small','Hidden'));
        if (post) button.classList.add('trainer');
        if (r.id === selection) button.setAttribute('aria-current','true');
        const kind = post ? 'Trainer' : r.payload?.trade ? 'Trader' : r.kind==='NPCs' ? readable(r.payload.kind).replace('SCRIPT','Resident').replace('ITEMBALL','Item').toLowerCase() : r.kind;
        button.append(el('small',local ? kind : kind+' · '+title(r.room.view)));
        if (r.kind === 'Dialogue') button.append(el('span',textOf(r.content[0]).slice(0,150),'audit-preview'));
        page.append(button);
      }
      results.append(page);
      shown += 100;
      if (shown < filtered.length) {
        const more = el('button','Show more · '+Math.max(0,filtered.length-shown)+' remaining','audit-link audit-more');
        more.onclick = appendPage; results.append(more);
      }
    }
    appendPage();
  }
  let refreshTimer;
  search.addEventListener('input',()=>{
    clearTimeout(refreshTimer);
    refreshTimer=setTimeout(refresh,100);
  });
  search.onkeydown = e => {
    if (e.key==='Enter') { refresh(); results.querySelector('a')?.click(); }
  };
  mode.onchange=refresh;
  world.onchange=refresh;
  return {
    label: id => display(recById.get(id)),
    trainer: id => trainer(recById.get(id)),
    trainerId(id) {
      const post = id && trainerGuide()?.byId(id);
      return post && recordsByRoom.get(post.section)?.find(r=>trainer(r)===post)?.id;
    },
    open(map,id,pins,time) {
      byId('audit-summary').textContent=trainerGuide() ? '' : 'Trainer data unavailable.';
      period=time;
      activeView=map.id;
      let record=recById.get(id);
      if (record?.room.view!==map.id) record=null;
      show(record);
      refresh();
      for (const post of recordsByView.get(map.id)||[]) {
        if (post.kind!=='Events' || !hasPosition(post) || post.payload?.kind!=='interact') continue;
        const button=el('button',null,'pin sign');
        button.title=display(post);
        button.setAttribute('aria-label',button.title);
        button.classList.toggle('selected',selection===post.id);
        button.style.left=(post.x+.5)/map.width*100+'%';
        button.style.top=(post.y+.5)/map.height*100+'%';
        button.onclick=()=>navigate(activeView,post.id);
        pins.append(button);
      }
      return locationOf(record);
    }
  };
}

function crop(atlas,rect,scale) {
  const frame=el('span',null,'crop');
  frame.setAttribute('aria-hidden','true');
  const img=new Image();
  img.alt='';
  img.src=guideAsset(atlas);
  frame.append(img);
  positionCrop(frame,rect,scale);
  return frame;
}

function positionCrop(frame,[x,y,w,h],scale) {
  const img=frame.firstChild;
  frame.style.width=w*scale+'px';
  frame.style.height=h*scale+'px';
  img.style.transformOrigin='top left';
  img.style.transform='translate('+(-x*scale)+'px,'+(-y*scale)+'px) scale('+scale+')';
}

function inspectArt(details,snapshot,actor,post,guide,travel) {
  if (!actor && !post) return;
  const art=el('div',null,'art');
  const walk=el('div'), battle=el('div');
  const pose=el('div',null,'pose');
  const caption=el('small');
  const portrait=post && guide?.portrait(post);
  if (portrait) portrait.title=post.portrait;
  const controls=el('div',null,'playback');
  const dir=el('select');
  dir.setAttribute('aria-label','Facing direction');
  for (const key of ['down','left','up','right']) {
    if (actor?.frames?.[key]?.length) dir.add(new Option(key[0].toUpperCase()+key.slice(1),key));
  }
  if (actor && actor.frames?.[actor.facing]) dir.value=actor.facing;
  const motion=matchMedia('(prefers-reduced-motion: reduce)');
  let playing=!motion.matches, timer, index=0, zoom=1;
  const play=el('button'), next=el('button','›'), replay=el('button','↺'), size=el('button','2×');
  next.setAttribute('aria-label','Next frame');
  replay.setAttribute('aria-label','Replay walking frames');
  size.setAttribute('aria-label','Toggle sprite magnification');
  if (dir.length) {
    walk.append(pose,caption);
    art.append(walk);
    controls.append(dir,play,next,replay);
  } else if (actor) details.append(el('p','Walking frames unavailable.'));
  if (portrait) {
    battle.append(portrait,el('small','Front · Static'));
    art.append(battle);
  }
  if (post && !portrait) details.append(el('p','Battle portrait unavailable.'));
  if (!dir.length && !portrait) return;
  controls.append(size);
  details.append(art,controls);
  const clips=el('div',null,'clips');
  details.append(clips);
  const talking=post && guide?.talking(post);
  if(talking){
    const conversation=el('details');
    conversation.append(el('summary','Conversation portrait'),talking,
      el('small','Native dialogue framing · base pose'));
    clips.append(conversation);
  }
  const strip=el('details');
  const framesList=el('div',null,'frames');
  if (dir.length) {
    strip.append(el('summary','Field frames'),framesList);
    clips.append(strip);
  }
  function drawStrip() {
    const frames=actor?.frames?.[dir.value];
    if (!frames) return;
    framesList.replaceChildren();
    frames.forEach((rect,i)=>{
      const button=el('button');
      button.append(crop(snapshot.atlas,rect,Math.max(1,Math.floor(32/rect[2]))));
      button.setAttribute('aria-label','Frame '+(i+1));
      button.onclick=()=>{playing=false;index=i;paint();};
      framesList.append(button);
    });
    if (frames.length>1) framesList.append(el('small','Preview · '+(actor.frameMs || 200)+' ms per frame'));
  }
  const stopTravel=portrait ? battleMotion(travel,post,portrait,battle,clips,motion) : null;
  drawStrip();
  function paint() {
    clearTimeout(timer);
    size.textContent=zoom===1?'2×':'1×';
    if (portrait) portrait.style.width=portrait.style.height=56*zoom+'px';
    const frames=actor?.frames?.[dir.value];
    if (!frames) return;
    const moving=frames.length>1;
    play.hidden=next.hidden=replay.hidden=!moving;
    play.textContent=playing?'Pause':'Play';
    caption.textContent=moving?'Walk · '+(index+1)+' / '+frames.length:'Field · Static';
    framesList.querySelectorAll('button').forEach((b,i)=>b.setAttribute('aria-pressed',i===index));
    const rect=frames[index];
    const scale=Math.min(3*zoom,Math.max(1,Math.floor(112/Math.max(rect[2],rect[3]))));
    if (!pose.firstChild) pose.append(crop(snapshot.atlas,rect,scale));
    else positionCrop(pose.firstChild,rect,scale);
    if (playing && moving && !document.hidden && !window.frameElement?.hidden)
      timer=setTimeout(()=>{index=(index+1)%frames.length;paint();},actor.frameMs || 200);
  }
  dir.onchange=()=>{index=0;drawStrip();paint();};
  next.onclick=()=>{playing=false;index=(index+1)%actor.frames[dir.value].length;paint();};
  play.onclick=()=>{playing=!playing;paint();};
  replay.onclick=()=>{index=0;playing=true;paint();};
  size.onclick=()=>{zoom=3-zoom;paint();};
  function reduce(){if(motion.matches){playing=false;paint();}}
  motion.addEventListener('change',reduce);
  const events=['northstar-visibility','visibilitychange'];
  for(const event of events) document.addEventListener(event,paint);
  paint();
  return ()=>{
    stopTravel?.();
    clearTimeout(timer);
    motion.removeEventListener('change',reduce);
    for(const event of events) document.removeEventListener(event,paint);
  };
}

// Run the exported opponent tracks once. The field walk is a separate pose preview.
function battleMotion(data,post,portrait,battle,clips,motion) {
  const cell=data?.portraits.indexOf(post.portrait);
  if (data?.schema!==1 || !(cell>=0)) {
    clips.append(el('small','Battle movement unavailable.'));
    return;
  }
  const panel=el('details');
  const track=el('select');
  track.setAttribute('aria-label','Battle animation');
  for (const [name,key] of [['Entrance','introX'],['Withdrawal','exitX'],['Result','resultX']])
    track.add(new Option(name,key));
  const controls=el('div',null,'playback');
  const play=el('button'), step=el('button','›'), replay=el('button','↺');
  step.setAttribute('aria-label','Next battle frame');
  replay.setAttribute('aria-label','Replay battle animation');
  controls.append(track,play,step,replay);
  const range=el('input');
  range.type='range';
  range.min=0;
  range.setAttribute('aria-label','Battle frame');
  const label=el('small');
  panel.append(el('summary','Battle motion'),controls,range,label);
  clips.append(panel);

  const scene=el('div',null,'travel');
  const size=data.cell;
  scene.style.width=data.width+'px';
  scene.style.height=size+'px';
  const shadow=crop(data.file,[cell%data.columns*size,Math.floor(cell/data.columns)*size,size,size],1);
  const front=portrait.cloneNode();
  front.style.width=front.style.height=size+'px';
  scene.append(shadow,front);
  const caption=battle.querySelector('small');
  battle.prepend(scene);
  let frame=0, start, request, playing=false, disposed=false;
  function draw() {
    cancelAnimationFrame(request);
    const frames=data[track.value];
    const intro=track.value==='introX';
    const total=frames.length+Number(intro);
    const end=frame>=total-1;
    if (end) playing=false;
    frame=Math.min(frame,total-1);
    const position=frames[frame] ?? 96;
    const blackout=intro && !end;
    const active=panel.open || playing;
    portrait.hidden=active;
    scene.hidden=!active;
    shadow.hidden=!blackout;
    front.hidden=blackout;
    (blackout?shadow:front).style.left=position+'px';
    caption.textContent=active?track.selectedOptions[0].text:'Front · Static';
    label.textContent='Frame '+(frame+1)+' / '+total+' · X '+position+' · '+data.tickMs.toFixed(2)+' ms';
    range.max=total-1;
    range.value=frame;
    play.textContent=playing?'Pause':'Play';
    if (playing && !document.hidden && !window.frameElement?.hidden) {
      request=requestAnimationFrame(now=>{
        start ??= now-frame*data.tickMs;
        frame=Math.floor((now-start)/data.tickMs);
        draw();
      });
    }
  }
  function run(auto=false) {
    frame=0;
    playing=!auto || !motion.matches;
    start=null;
    draw();
  }
  function pause(){playing=false;draw();}
  panel.ontoggle=()=>panel.open ? run(true) : pause();
  track.onchange=()=>run(true);
  play.onclick=()=>{
    if (frame===Number(range.max)) return run();
    start=null;
    playing=!playing;
    draw();
  };
  replay.onclick=()=>run();
  step.onclick=()=>{frame=(frame+1)%(Number(range.max)+1);pause();};
  range.oninput=()=>{frame=Number(range.value);pause();};
  function visibility(){start=null;draw();}
  motion.addEventListener('change',pause);
  document.addEventListener('visibilitychange',visibility);
  document.addEventListener('northstar-visibility',visibility);
  draw();
  const img=shadow.querySelector('img');
  img.decode().then(()=>{
    if (!disposed && !panel.open && !motion.matches) run(true);
  }).catch(()=>{
    if (!disposed) panel.replaceWith(el('small','Entrance art unavailable.'));
  });
  return ()=>{
    disposed=true;
    cancelAnimationFrame(request);
    panel.ontoggle=null;
    motion.removeEventListener('change',pause);
    document.removeEventListener('visibilitychange',visibility);
    document.removeEventListener('northstar-visibility',visibility);
  };
}
