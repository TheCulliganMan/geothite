// Presentation of release-bound runtime data. No campaign simulation or
// inferred dialogue/flags are generated in the browser.
import { guideAction, guideHref } from './guide.js';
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

export async function loadWorldAudit(capture, maps, navigate, focus, trainerGuide) {
  const results = byId('audit-results');
  const details = byId('audit-detail');
  const search = byId('audit-search');
  const mode = byId('audit-mode');
  const world = byId('audit-world');
  const response = await fetch('world-audit.json');
  if (!response.ok) throw new Error('Missing world audit');
  const data = await response.json();
  for (const [key, expected] of Object.entries({source:capture.source, packSha256:capture.packSha256,
    contentSha256:capture.contentSha256, edition:capture.hostedEdition, version:capture.hostedVersion})) {
    if (data[key] !== expected) throw new Error('World audit mismatch: ' + key);
  }
  const byView = new Map(maps.map(m => [m.id,m]));
  if (data.schema !== 1 || !Array.isArray(data.maps) || data.maps.some(room => !byView.has(room.view))) throw new Error('Incomplete world audit');
  const rooms = new Map(data.maps.map(m => [m.id,m]));
  const title = id => byView.get(id)?.name || id;
  const flagIndex = data.flags || {};
  byId('audit-summary').textContent = data.coverage.mapSections + ' rooms · ' + data.coverage.objects +
    ' objects · ' + data.coverage.dialogueLabels + ' text labels · ' + data.coverage.storySteps + ' story steps';
  let activeView, selection, markerLayout = [];
  function entry(room, kind, id, label, content, x, y, source, payload) {
    return {room,kind,id,label,content,x,y,source,payload};
  }
  const records = data.maps.flatMap(room => [
    ...(room.objects || []).map(o => entry(room,'NPCs',o.id,o.name || o.label || o.script,
      [o.label,o.script,o.sprite,o.visibilityFlag],o.x,o.y,o.script,o)),
    ...(room.triggers || []).map((t,i) => entry(room,'Events',room.id+':trigger:'+i,t.script || t.kind,
      [t.kind,t.scene],t.x,t.y,t.script,t)),
    ...(room.doors || []).map((d,i) => entry(room,'Events',room.id+':door:'+i,
      'Door → '+title(d.toView || d.toMap),[d.toMap,d.targetWarp],d.x,d.y,null,d)),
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
    record.search = normalize([record.label,record.room.id,title(record.room.view),...record.content.map(textOf),...linked.map(r => r.label),...positions.flatMap(r => [r.label,...r.content])].join(' '));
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
      box.append(link((use.action || 'Uses')+' · '+title(use.view)+' · '+use.script,target));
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
      textBlock('Script',name+' · no indexed dialogue or story actions');
      return;
    }
    const list = el('ol',null,'audit-steps');
    for (const s of steps) {
      const row = el('li',null,'story-'+String(s.kind).replace(/[^a-z-]/gi,''));
      row.append(el('small',(s.at != null ? '#'+s.at+' · ' : '')+(s.kind === 'branch' ? 'Branch' : readable(s.kind)),'step-kind'));
      if (s.kind === 'dialogue') {
        row.append(el('p',textOf(record.room.dialogue?.[s.label] ?? '[unresolved text]').replace(/\s+/g,' '),'audit-text'));
        const target = recById.get(record.room.id+':text:'+s.label);
        if (target) row.append(link(s.label,target));
      } else if (s.kind === 'branch') {
        const heading = branchTitle(s);
        row.append(el('strong',heading));
        if (s.predicate && heading.startsWith('conditional')) row.append(el('p',textOf(s.predicate),'audit-text'));
        if (s.branch === 'conditional' && !s.predicate) row.append(el('p','Depends on the previous script result.','audit-text'));
        const target = recById.get(scriptId(record.room,s.target));
        const label = '→ '+(s.target || 'Unresolved target');
        if (target) row.append(link(label,target,'audit-link branch-link'));
        else row.append(el('p',label+(s.targetScope ? ' · '+s.targetScope : '')));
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
          if (target) row.append(link(label,target));
        }
        if (s.callback) {
          const target = recById.get(scriptId(record.room,s.callback));
          row.append(target ? link('After battle → '+s.callback,target) : el('p','After battle → '+s.callback,'audit-text'));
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
    selection = record?.id;
    details.replaceChildren();
    if (!record) return;
    const head = el('div',null,'audit-detail-head');
    const close = el('button','×','audit-close');
    close.type = 'button'; close.setAttribute('aria-label','Close audit record');
    close.onclick = () => navigate(record.room.view,'');
    head.append(el('h3',record.label),close);
    details.append(head, el('p',record.kind+' · '+title(record.room.view),'audit-location'));
    if (hasPosition(record)) {
      const locate = el('button','Locate on map · '+record.x+', '+record.y,'audit-link locate');
      locate.onclick = () => focus(record.x+.5,record.y+.5);
      details.append(locate);
    }
    if (record.kind === 'Dialogue') {
      textBlock('Dialogue',record.content[0]);
      showSources(record);
    } else if (record.kind === 'Story') {
      showSources(record);
      story(record,record.source);
    } else if (record.kind === 'Flags') {
      details.append(el('h4','Reads & writes'),flagReferences(record.source,record));
    } else {
      const info = el('details');
      info.append(el('summary','Map and script details'),el('p',[record.room.id,...record.content].filter(Boolean).map(textOf).join(' · '),'audit-text'));
      details.append(info);
      if (record.payload?.dynamic) details.append(el('p','The destination is selected during play.'));
      else if (record.payload?.toView && byView.has(record.payload.toView)) {
        const door = el('a','Enter '+title(record.payload.toView),'audit-link locate');
        const {toView,toX,toY} = record.payload;
        guideAction(door,guideHref(toView,{guide:'audit',x:toX+.5,y:toY+.5,z:1.5}),
          () => navigate(toView,'',{x:toX,y:toY}));
        details.append(door);
      }
      const guide = trainerGuide();
      const trainer = record.kind === 'NPCs' && guide?.forActor(record.room.id,record.payload);
      if (trainer) {
        const button = el('a','Open trainer card','audit-link locate');
        guideAction(button,guideHref(trainer.view,{guide:'trainers',trainer:trainer.id}),() => guide.showTrainer(trainer));
        details.append(button);
      }
      if (record.source) story(record,record.source);
    }
  }
  function refresh() {
    const q = normalize(search.value.trim()).split(/\s+/).filter(Boolean);
    const kind = mode.value;
    const all = world.checked;
    const filtered = (all?records:recordsByView.get(activeView)||[]).filter(r => (kind==='All'||r.kind===kind) && q.every(word => r.search.includes(word)));
    results.replaceChildren();
    byId('audit-count').textContent = filtered.length+' matches · '+(all?'All locations':'This location');
    if (!filtered.length) { results.append(el('p','No matches. Try another word or category.')); return; }
    let shown = 0;
    function appendPage() {
      results.querySelector('.audit-more')?.remove();
      const page = document.createDocumentFragment();
      for (const r of filtered.slice(shown,shown+100)) {
        const button = link(r.label,r);
        if (r.id === selection) button.setAttribute('aria-current','true');
        button.append(el('small',r.kind+' · '+title(r.room.view)));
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
  let hadQuery = false;
  search.addEventListener('input',()=>{
    const hasQuery = !!search.value.trim();
    if (hasQuery !== hadQuery) world.checked = hasQuery;
    hadQuery=hasQuery;
    clearTimeout(refreshTimer);refreshTimer=setTimeout(refresh,100);
  });
  mode.addEventListener('change',refresh);
  world.addEventListener('change',refresh);
  function layout(unit) {
    const anchors = [];
    for (const item of markerLayout) {
      const nearby = item.record.id !== selection && anchors.find(a =>
        a.record.id !== selection && Math.hypot(item.record.x-a.record.x,item.record.y-a.record.y)*unit<26);
      item.button.hidden = !!nearby;
      if (nearby) nearby.members.push(item.record);
      else {item.members=[item.record];anchors.push(item);}
    }
    for (const item of anchors) {
      const count=item.members.length, r=item.record;
      item.button.textContent = count>1 ? String(count) : r.kind==='NPCs'?'•':r.payload?.toView?'↗':'!';
      item.button.setAttribute('aria-label',count>1 ? count+' nearby records; zoom in' : r.label);
      item.button.onclick = count>1 ? ()=>focus(r.x+.5,r.y+.5,true) : ()=>navigate(activeView,r.id);
      item.button.classList.toggle('cluster',count>1);
    }
  }
  return {
    layout,
    open(map,id,pins) {
      activeView=map.id;
      let record=recById.get(id);
      if (record?.room.view!==map.id) record=null;
      show(record); refresh();
      markerLayout=[];
      // Keep actual object and event pins distinct from derived script
      // positions. No fake pin if a dialogue has multiple possible sources.
      for (const post of (recordsByView.get(map.id)||[]).filter(r=>hasPosition(r) && (r.kind==='NPCs'||r.kind==='Events'))) {
        const button=el('button',null,'pin audit-pin');
        button.type='button'; button.title=post.label; button.tabIndex=-1;
        button.style.left=(post.x+.5)/map.width*100+'%';
        button.style.top=(post.y+.5)/map.height*100+'%';
        if (selection===post.id) button.classList.add('selected');
        markerLayout.push({record:post,button});
        pins.append(button);
      }
      return record;
    }
  };
}
