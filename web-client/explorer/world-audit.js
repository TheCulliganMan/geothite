// Runtime-exported, map-linked audit data. No campaign simulation in the browser.
const byId = id => document.getElementById(id);
const el = (tag, text, cls) => {
  const node = document.createElement(tag);
  if (text) node.textContent = text;
  if (cls) node.className = cls;
  return node;
};
const readable = name => (name || '').replace(/^OBJECTTYPE_/, '').replaceAll('_', ' ');

export async function loadWorldAudit(capture, maps, navigate, focus) {
  const panel = byId('audit-panel');
  const results = byId('audit-results');
  const details = byId('audit-detail');
  const search = byId('audit-search');
  const mode = byId('audit-mode');
  const response = await fetch('world-audit.json');
  if (!response.ok) throw new Error('Missing world audit');
  const data = await response.json();
  for (const [key, expected] of Object.entries({source:capture.source, packSha256:capture.packSha256,
    contentSha256:capture.contentSha256, edition:capture.hostedEdition, version:capture.hostedVersion})) {
    if (data[key] !== expected) throw new Error('World audit mismatch: ' + key);
  }
  if (data.schema !== 1 || data.maps.some(room => !maps.some(map => map.id === room.view))) throw new Error('Incomplete world audit');
  const byView = new Map(maps.map(m => [m.id,m]));
  const rooms = new Map(data.maps.map(m => [m.id,m]));
  byId('audit-summary').textContent = data.coverage.mapSections + ' rooms · ' + data.coverage.objects +
    ' objects · ' + data.coverage.dialogueLabels + ' text labels · ' + data.coverage.storySteps + ' story steps';
  let activeView, selection;
  function entry(room, kind, id, label, content, x, y) {
    return {room,kind,id,label,content,x,y};
  }
  const records = data.maps.flatMap(room => [
    ...room.objects.map(o => entry(room,'NPCs',o.id,o.label,[o.script,o.sprite,o.visibilityFlag],o.x,o.y)),
    ...room.triggers.map((t,i) => entry(room,'Events',room.id+':trigger:'+i,t.script,[t.kind,t.scene],t.x,t.y)),
    ...Object.entries(room.dialogue).map(([label,text]) => entry(room,'Dialogue',room.id+':text:'+label,label,[text])),
    ...Object.entries(room.scripts).map(([label, steps]) => entry(room,'Story',room.id+':script:'+label,label,steps.map(s => Object.values(s).join(' ')))),
  ]);
  const recById = new Map(records.map(r => [r.id,r]));
  const scriptId = (r,name) => r.room.id+':script:'+name;
  function link(label, target) {
    const button = el('button',label,'audit-link');
    button.type = 'button';
    button.onclick = () => navigate(target.room.view,target.id);
    return button;
  }
  function textBlock(title,text) {
    details.append(el('h4',title), el('p',text,'audit-text'));
  }
  function story(r, name, visited = new Set()) {
    if (visited.has(name)) return;
    visited.add(name);
    const steps = r.room.scripts[name] || [];
    if (!steps.length) { textBlock('Script',name + ' · no indexed dialogue or story actions'); return; }
    const list = el('ol',null,'audit-steps');
    for (const s of steps) {
      const row = el('li');
      if (s.kind === 'dialogue') row.append(el('strong','Dialogue'), el('p',r.room.dialogue[s.label] ?? '[unresolved text]','audit-text'));
      else if (s.kind === 'branch') {
        row.append(el('strong',readable(s.branch) + (s.condition ? ': ' + s.condition : '')));
        const target = recById.get(scriptId(r,s.target));
        if (target) row.append(link(s.target,target));
        else row.append(el('span',s.target));
      } else if (s.kind === 'flag') {
        row.append(el('strong',s.action+' '+s.flag));
        const other = (data.flags[s.flag] || []).filter(f => f.map !== r.room.id || f.script !== name);
        if(other.length) {
          const references = el('details'); references.append(el('summary',other.length+' related story steps'));
          other.forEach(f => {
            const target = recById.get(f.map+':script:'+f.script);
            if(target) references.append(link(f.action+' · '+byView.get(f.view).name,target));
          });
          row.append(references);
        }
      } else row.append(el('strong',s.kind), el('span',Object.entries(s).filter(([key,val])=>!['at','kind'].includes(key)&&val!=null).map(([,val])=>val).join(' · ')));
      list.append(row);
    }
    details.append(list);
  }
  function show(r) {
    selection = r?.id;
    details.replaceChildren();
    if (!r) return;
    details.append(el('h3',r.label), el('p',byView.get(r.room.view).name+' · '+r.room.id,'audit-location'));
    if (r.x != null) {
      const locate = el('button','Locate on map','audit-link');
      locate.onclick = () => focus(r.x+.5,r.y+.5);
      details.append(locate,el('p','Tile '+r.x+', '+r.y));
    }
    if (r.kind === 'Dialogue') textBlock('Dialogue',r.content[0]);
    else if (r.kind === 'Story') story(r,r.label);
    else {
      const source = r.kind === 'NPCs' ? r.content[0] : r.label;
      textBlock(r.kind,r.content.filter(Boolean).join(' · '));
      story(r,source);
    }
  }
  function refresh() {
    const q = search.value.trim().toLocaleLowerCase();
    const kind = mode.value;
    const filtered = records.filter(r => (kind==='All'||r.kind===kind) &&
      (q ? [r.label,r.room.id,byView.get(r.room.view).name,...r.content].join(' ').toLocaleLowerCase().includes(q) : r.room.view===activeView));
    results.replaceChildren();
    byId('audit-count').textContent = filtered.length+' matches'+(q?' across the world':' here');
    // Rendering a long search list must not stall map pan/zoom.
    for (const r of filtered.slice(0,120)) {
      const button=link(r.label,r);
      button.append(el('small',r.kind+' · '+byView.get(r.room.view).name));
      results.append(button);
    }
    if (filtered.length > 120) results.append(el('p','Showing first 120. Narrow your search.'));
  }
  search.addEventListener('input',refresh);
  mode.addEventListener('change',refresh);
  return {
    open(map,id,pins) {
      activeView=map.id;
      let r=recById.get(id);
      if (r?.room.view!==map.id) r=null;
      show(r); refresh();
      for (const post of records.filter(r=>r.room.view===map.id && r.x!=null)) {
        const button=el('button',post.kind==='NPCs'?'•':'!', 'pin audit-pin');
        button.type='button'; button.title=post.label;
        button.setAttribute('aria-label',post.label);
        button.style.left=(post.x+.5)/map.width*100+'%';
        button.style.top=(post.y+.5)/map.height*100+'%';
        if (selection===post.id) button.classList.add('selected');
        button.onclick=()=>navigate(map.id,post.id);
        pins.append(button);
      }
      return r;
    }
  };
}
