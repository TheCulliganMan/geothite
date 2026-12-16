'use strict';
// All sound synthesis, waveform analysis and WAV encoding happen in Rust.
const $ = id => document.getElementById(id);
const catalog = JSON.parse($('catalog').textContent);
const cries = catalog.filter(t => t.kind==='cry');
const legendaries = cries.filter(t=>t.legendary);
const music = catalog.filter(t => t.kind==='music');
const effects = catalog.filter(t => t.kind==='sound_effect');
const libraries = {cries,music,effects};
const labels = {cries:'Cries',music:'Music',effects:'Sound Effects'};
const tabOf = t => t.number?'cries':t.kind==='sound_effect'?'effects':'music';
const tabs = [...document.querySelectorAll('[data-tab]')];
const player = document.querySelector('.player');
const dialog = document.querySelector('dialog');
const esc = str => String(str).replaceAll('&','&amp;').replaceAll('<','&lt;').replaceAll('>','&gt;').replaceAll('"','&quot;');
const icon = id => `<svg aria-hidden="true" class="icon"><use href="#i-${id}"/></svg>`;
const dex = t => String(t.number || libraries[tabOf(t)].indexOf(t)+1).padStart(3,'0');
const seconds = t => t.frames/22050;
const clock = s => Math.floor(s/60)+':'+String(Math.floor(s%60)).padStart(2,'0');
const time = (t,s) => t.kind==='music' ? clock(s) : s.toFixed(2)+' s';
const norm = s => s.normalize('NFD').replace(/\p{M}/gu,'').toLowerCase().replace(/[_-]/g,' ');
const colors = {Grass:'#91df92', Water:'#88bcff', Fire:'#ff9977', Poison:'#dba1ff',
  Flying:'#b3caff', Bug:'#c3d875', Electric:'#ffdc72', Dragon:'#b0a0ff', Psychic:'#ff96bf',
  Ice:'#8de8eb', Dark:'#c6b8cf', Ghost:'#c1a9ff', Rock:'#dec086', Steel:'#accbdb',
  Fighting:'#ff938e', Normal:'#c6c9d6', Ground:'#dca577', Fairy:'#f7b1ee', Minnesota:'#ffcc90'};
const chips = values => values.map(v=>`<span class="chip" style="--type:${colors[v]||'#bdb4ef'}">${esc(v)}</span>`).join('');
const image = t => `<img alt="" src="${esc(t.image)}">`;
const favoriteKey = 'northstar.sound.favorites.v1';
let favorites = new Set();
try { favorites = new Set(JSON.parse(localStorage.getItem(favoriteKey) || '[]')); } catch {}
let tab = 'cries', current = cries[0], shown = [], queue = [], messageTimer;
let context, gain, source, pending, loop = false, offset = 0, epoch = 0, lastVolume = 65;
let token = 0, animation, wait, audioCheck, sequence = false;
let solo = 0, page = -1;
const score = $('score'), voices = [...$('voices').children];
function notify(message) {
  clearTimeout(messageTimer);
  $('message').textContent = message;
  $('message').hidden = false;
  messageTimer = setTimeout(() => $('message').hidden = true, 3500);
}
function symbol(button, name, label) {
  button.innerHTML = icon(name);
  button.title = label;
  button.setAttribute('aria-label',label);
}
function starState(button,t) {
  const on = favorites.has(t.id);
  button.setAttribute('aria-pressed',on);
  button.title = on ? 'Remove '+t.name+' from favorites' : 'Add '+t.name+' to favorites';
  button.setAttribute('aria-label',button.title);
}
function toggleStar(t) {
  if(favorites.has(t.id)) favorites.delete(t.id);
  else favorites.add(t.id);
  try {localStorage.setItem(favoriteKey,JSON.stringify([...favorites]));}
  catch {notify('Favorites will last until you close this page.');}
  starState($('save'),current);
  if(tab==='favorites') list();
  else {
    const star = $('row-'+t.id)?.querySelector('.heart');
    if(star) starState(star,t);
  }
  counts();
}
function counts() {
  tabs.forEach(b=>b.querySelector('span').textContent=libraries[b.dataset.tab]?.length ??
    catalog.filter(t=>favorites.has(t.id)).length);
}
function collection(target,filter='') {
  tab=target;
  tabs.forEach(b=>b.setAttribute('aria-pressed',b.dataset.tab===tab));
  const isCry=tab==='cries';
  const options = isCry ? [...new Set(cries.flatMap(t=>t.types))].sort() :
    tab==='favorites' ? Object.values(labels) : [...new Set(libraries[tab].map(t=>t.group))];
  if(isCry && legendaries.length) options.unshift('Legendaries');
  $('filter').replaceChildren(new Option(isCry?'All types':tab==='favorites'?'All sounds':'All categories',''),
    ...options.map(v=>new Option(v,v)));
  $('filter').value=filter;
  $('sort').value='default';
  $('search').value='';
  $('search').placeholder={cries:'Search by name or number',music:'Search tracks or places',
    effects:'Search effects, moves or places',favorites:'Search favorites'}[tab];
  list();
  // Album order may begin with a one-shot opening. Start on a game loop
  // without moving the opening in the list or overriding a direct choice.
  if(shown.length && !shown.includes(current)) {
    const first=tab==='music' ? shown.find(hasGameLoop) : null;
    select(first ?? shown[0],false);
  }
  else mark(true);
}
function list() {
  const q=norm($('search').value.trim()).replace(/^#/,'');
  const road=q.match(/^(?:minnesota )?route\s*0*(\d{1,2})$/);
  const filter=$('filter').value, sort=$('sort').value;
  const edition=tab==='cries' && filter==='Legendaries';
  if(tab==='cries') $('search').placeholder=edition?'Search cries':'Search by name or number';
  $('sort').options[0].textContent={cries:'Dex #',music:'Track #',effects:'Effect #',favorites:'Default'}[tab];
  $('filterName').textContent=$('filter').selectedOptions[0].text;
  $('sortName').textContent=$('sort').selectedOptions[0].text;
  let library=libraries[tab] ?? catalog.filter(t=>favorites.has(t.id));
  if(edition) library=legendaries;
  shown=library.filter(t=>{
    if(filter && !edition && !(tab==='favorites'?filter===labels[tabOf(t)]:t.types?.includes(filter)||t.group===filter)) return false;
    if(!q) return true;
    if(road && t.kind==='music') {
      return t.locations.some(place=>place==='Minnesota Route '+Number(road[1]));
    }
    if(/^\d+$/.test(q) && t.number) return dex(t).includes(q);
    const fields=[t.name,t.id,...(t.types||[]),t.place,t.group,...(t.locations||[])];
    if(t.group==='MN · Minigames & Casino') fields.push(t.note);
    if(t.legendary) fields.push('Legendary');
    return dex(t).includes(q) || norm(fields.join(' ')).includes(q);
  });
  if(sort==='name') shown.sort((a,b)=>a.name.localeCompare(b.name));
  if(sort==='short'||sort==='long') shown.sort((a,b)=>(a.frames-b.frames)*(sort==='short'?1:-1));
  $('edition').hidden=!edition;
  if(edition) {
    $('editionCount').textContent=shown.length+' legendary'+(shown.length===1?' cry':' cries');
    $('allCries').textContent='Show all '+cries.length+' cries';
  }
  const subtitle=t=>t.legendary?'Legendary':t.place;
  $('list').innerHTML=shown.map((t,i)=>`<div class="track" role="listitem" id="row-${esc(t.id)}">
    <button class="entry${t.kind==='sound_effect'?' effect':''}" data-index="${i}" aria-label="Play ${esc(t.name)}">
      <span class="no">${t.number?'#':''}${esc(dex(t))}</span>
      ${t.number? image(t):`<span class="album mn">${icon(tabOf(t))}</span>`}
      <span class="title">${esc(t.name)}${subtitle(t)?`<small>${esc(subtitle(t))}</small>`:''}</span>
      <span class="chips">${chips(t.types||[t.group])}</span>
      <span class="length">${time(t,seconds(t))}</span>
    </button>
    <button class="heart" data-index="${i}">${icon('heart')}</button></div>`).join('');
  $('list').querySelectorAll('.heart').forEach((button,i)=>starState(button,shown[i]));
  const emptyFavorites=tab==='favorites' && !library.length;
  $('empty').hidden=!!shown.length;
  $('empty').querySelector('p').textContent=emptyFavorites?'Use the heart beside a sound to save it here.':'No sounds match your search.';
  const clear=$('empty').querySelector('button');
  clear.textContent=emptyFavorites?'Browse cries':'Clear filters';
  clear.onclick=()=>collection(emptyFavorites?'cries':tab);
  $('list').scrollTop=0;
  for(const id of ['prev','next','random']) $(id).disabled=!shown.length;
  mark(false);
}
function mark(reveal) {
  document.querySelector('.track.selected')?.classList.remove('selected');
  const row=$('row-'+current.id);
  if(!row) return;
  row.classList.add('selected');
  if(reveal) {
    const box=$('list').getBoundingClientRect(), rect=row.getBoundingClientRect();
    if(rect.top<box.top) $('list').scrollTop+=rect.top-box.top;
    if(rect.bottom>box.bottom) $('list').scrollTop+=rect.bottom-box.bottom;
  }
}
function relatives(t) {
  const family=t.number?cries.filter(e=>e.family===t.family):[];
  const group=t.number?family:libraries[tabOf(t)].filter(e=>e.group===t.group);
  const title=t.number?'Evolution line':t.locations.length?'Heard in':t.kind==='sound_effect'?'Sound ID':'Collection';
  const action=t.number?'Play line':'Play category';
  const links=family.map(e=>`<button aria-current="${e===t}" data-id="${esc(e.id)}">${image(e)}${esc(e.name)}</button>`).join(icon('arrow'));
  $('related').innerHTML=`<div class="related-head">${title}
    ${group.length>1?`<button id="series">${icon('play')}${action}</button>`:''}</div>
    ${t.number?`<div class="line">${links}</div>`:`<div class="context">${esc(t.locations.join(' · ')||(t.kind==='sound_effect'?t.id:t.group+' · '+t.place))}</div>`}`;
  for(const b of $('related').querySelectorAll('[data-id]')) b.onclick=()=>select(family.find(e=>e.id===b.dataset.id));
  const actions=$('related').firstElementChild;
  const actionButton=(text,click)=>{
    const button=document.createElement('button');
    button.textContent=text;
    button.onclick=click;
    actions.append(button);
  };
  if(t.chart) actionButton('Score',()=>{score.showModal(); progress(position());});
  if($('series')) $('series').onclick=()=>{
    if(sequence) {stop();return;}
    const start=t.number?0:group.indexOf(t);
    const order=group.slice(start).concat(group.slice(0,start));
    select(order.shift(),true,order,true);
  };
}
function select(t,play=true,rest=[],inSeries=false) {
  if(!t) return;
  stop();
  current=t;
  page=-1;
  solo=0;
  if(!t.chart && score.open) score.close();
  $('refrain').hidden=t.loopStart==null;
  if($('hearLoop')) $('hearLoop').hidden=t.loopStart==null;
  if(t.chart) voices.slice(1).forEach((button,i)=>{
    button.disabled=t.chart.pages.every(parts=>!parts[i]);
    button.title=button.disabled?'This part rests throughout the piece':'Listen to '+button.textContent;
  });
  offset=0;
  // A single selection uses the game's exact loop. A requested sequence
  // must reach onended to advance, even when its entries are battle songs.
  previewRepeat=false;
  queue=rest;
  sequence=inSeries;
  setLoop(!inSeries && hasGameLoop(t));
  const effect=t.kind==='sound_effect';
  player.classList.toggle('music',t.kind==='music');
  player.classList.toggle('effect',effect);
  $('portrait').hidden=!t.number;
  if(t.image) $('portrait').src=t.image;
  $('tape').toggleAttribute('hidden',t.kind!=='music');
  $('speaker').toggleAttribute('hidden',!effect);
  $('badge').textContent=(t.number?'#':effect?'SFX ':'TRACK ')+dex(t);
  $('name').textContent=t.name;
  $('types').innerHTML=t.types?chips(t.types):'';
  starState($('save'),t);
  $('note').textContent=t.note||[t.place,t.group].filter(Boolean).join(' · ');
  $('wave').innerHTML=t.peaks.map(p=>`<i style="height:${Number(p)}%"></i>`).join('');
  $('duration').textContent=time(current,seconds(t));
  $('seek').max=seconds(t);
  progress(0);
  relatives(t);
  mark(true);
  if(play) start();
}
function step(delta) {
  const i=shown.indexOf(current);
  select(shown[(i<0?(delta>0?0:shown.length-1):i+delta+shown.length)%shown.length]);
}
function progress(s) {
  if(score.open && current.chart) followScore(s);
  const ratio=Math.min(1,s/seconds(current));
  $('seek').value=s;
  $('seek').setAttribute('aria-valuetext',time(current,s));
  $('elapsed').textContent=time(current,s);
  $('wave').style.setProperty('--at',ratio*100+'%');
  $('wave').style.setProperty('--show',s>0 && ratio<1?'1':'0');
  const bars=$('wave').children;
  for(let i=0;i<bars.length;i++) bars[i].classList.toggle('heard',i<bars.length*ratio);
}
async function recording(t) {
  // A following sibling means the HTML parser finished this recording.
  const id='wav-'+t.id;
  while(document.readyState==='loading' && !$(id)?.nextElementSibling) {
    await new Promise(resolve=>setTimeout(resolve,50));
  }
  const tag=$(id);
  if (!/^[\w-]+$/.test(t.id)) throw new Error('Invalid recording ID');
  const file=tag.dataset.file;
  if (file && location.protocol!=='file:') {
    if (file!=='Recordings/'+t.id+'.wavz') throw new Error('Invalid recording path');
    // Keep the score, length and loop points paired with this recording.
    const {recordingBytes}=await import('/northstar/cry.js');
    return recordingBytes(t.id,t.checksum);
  }
  // Only the offline Rust --linked export uses scripts for file: access.
  let text=tag.textContent.trim();
  if (file) {
    if (file!=='Recordings/'+t.id+'.js') throw new Error('Invalid local recording path');
    text=await new Promise((resolve,reject)=>{
      const part=document.createElement('script');
      part.src=file;
      part.onload=()=>{resolve(part.wav);part.remove();};
      part.onerror=()=>{reject(new Error('Missing recording '+t.id));part.remove();};
      document.head.append(part);
    });
  }
  const bytes=Uint8Array.fromBase64 ? Uint8Array.fromBase64(text) : Uint8Array.from(atob(text),c=>c.charCodeAt(0));
  const stream=new Blob([bytes]).stream().pipeThrough(new DecompressionStream('gzip'));
  return new Response(stream).arrayBuffer();
}
function hasGameLoop(t) {
  return t.loopStart!=null && t.loopEnd>t.loopStart && t.loopEnd<=t.frames;
}
function position() {
  if(!source) return offset;
  const s=offset + context.currentTime-epoch;
  const end=(current.loopEnd || current.frames)/22050, begin=(current.loopStart || 0)/22050;
  return loop && s>=end ? begin + (s-end)%(end-begin) : Math.min(s,seconds(current));
}
function tick() {
  progress(position());
  animation=requestAnimationFrame(tick);
}
function updatePlayback() {
  const action=source||sequence?'Pause':'Play';
  $('scorePlay').textContent=pending?'Cancel':action;
  player.classList.toggle('playing',!!source);
  if(pending) symbol($('play'),'close','Cancel loading');
  else symbol($('play'),action.toLowerCase(),action);
  if($('series')) $('series').innerHTML=sequence?icon('pause')+'Stop':icon('play')+(current.number?'Play line':'Play category');
}
function stop() {
  token++;
  clearTimeout(wait);
  clearTimeout(audioCheck);
  cancelAnimationFrame(animation);
  if(source) {
    offset=position();
    source.onended=null;
    source.stop();
    source.disconnect();
  }
  if(pending) $('elapsed').textContent=time(current,offset);
  source=pending=null;
  if(sequence) endSequence();
  queue=[];
  updatePlayback();
}
function volume(value) {
  $('volume').value=value;
  $('volume').style.setProperty('--vol',value+'%');
  symbol($('mute'),value>0?'volume':'muted',value>0?'Mute':'Unmute');
  if(gain) gain.gain.value=value/100;
  if(value>0) lastVolume=value;
}
function setLoop(on) {
  const s=position();
  loop=on;
  if(loop) {sequence=false;queue=[];clearTimeout(wait);}
  const game=hasGameLoop(current);
  $('loop').setAttribute('aria-pressed',loop);
  $('loop').setAttribute('aria-label',game?'Game loop':'Repeat recording');
  $('loop').title=game?'Loop from the in-game cue':'Repeat recording';
  $('loopStatus').classList.toggle('active',loop);
  if(sequence) $('loopStatus').textContent=current.number?'Play line · once each':'Play category · once each';
  else if(!game) $('loopStatus').textContent=loop?'Repeat on':'Plays once';
  else $('loopStatus').textContent=loop?'Game loop on · from '+clock(current.loopStart/22050):'Game loop off';
  if(source) {
    offset=s;
    epoch=context.currentTime;
    source.loop=on;
  }
  updatePlayback();
}
function endSequence() {
  sequence=false;
  setLoop(hasGameLoop(current));
}
function releaseAudio() {
  if(!context) return;
  context.onstatechange=null;
  if(context.state!=='closed') context.close().catch(()=>{});
  context=gain=null;
}
function openAudio() {
  // Select media playback on iPhone before opening the device. A suspended
  // or interrupted device left by a previous session may never resume.
  try {
    if(navigator.audioSession) navigator.audioSession.type='playback';
  } catch { /* Session selection is optional in embedded browsers. */ }
  if(context?.state==='running') return;
  releaseAudio();
  context=new AudioContext({sampleRate:22050});
  gain=context.createGain();
  gain.connect(context.destination);
  volume(Number($('volume').value));
  context.onstatechange=()=>{
    if(context.state==='running' || (context.state==='suspended' && !source)) return;
    stop();
    releaseAudio();
  };
}
// Safari can leave resume() pending or report a running context with a
// frozen clock after an interruption. Don't time out a slow recording load.
function checkAudio() {
  const clock=context.currentTime;
  audioCheck=setTimeout(()=>{
    if(source && context.currentTime>clock) {
      checkAudio();
      return;
    }
    stop();
    releaseAudio();
    notify('Audio paused. Tap Play to try again.');
  },1500);
}
let buffered;
async function start() {
  const t=current, request=++token;
  const id=solo?t.id+'-'+solo:t.id;
  if(offset>=seconds(t)) offset=0;
  pending=request;
  $('message').hidden=true;
  $('elapsed').textContent='Loading…';
  updatePlayback();
  try {
    // Activate inside the tap, before fetching or decoding the recording.
    openAudio();
    if(context.state!=='running') {
      checkAudio();
      await context.resume();
      if(request!==token) return;
      clearTimeout(audioCheck);
    }
    if(buffered?.id!==id) {
      const wav=await recording({id,checksum:t.checksum});
      if(request!==token) return;
      const data=await context.decodeAudioData(wav);
      if(request!==token) return;
      buffered={id,data};
    }
    if(context.state!=='running') throw new Error('Audio interrupted');
    pending=null;
    source=context.createBufferSource();
    source.buffer=buffered.data;
    source.loopStart=(t.loopStart||0)/22050;
    source.loopEnd=(t.loopEnd||t.frames)/22050;
    source.loop=loop;
    source.connect(gain);
    source.onended=()=>{
      if(request!==token) return;
      clearTimeout(audioCheck);
      cancelAnimationFrame(animation);
      source.disconnect();
      source=null;
      offset=0;
      progress(seconds(t));
      if(queue.length) {
        wait=setTimeout(()=>select(queue[0],true,queue.slice(1),true),t.kind==='music'?50:400);
      } else {
        if(sequence) endSequence();
        updatePlayback();
      }
    };
    epoch=context.currentTime;
    source.start(0,offset);
    checkAudio();
    updatePlayback();
    tick();
  } catch(error) {
    if(request!==token) return;
    stop();
    releaseAudio();
    notify('Could not play this recording. Tap Play to retry.');
    console.error(error);
  }
}
function jump(s,channel=solo) {
  const resume=!!(pending||source||sequence);
  stop();
  solo=channel;
  offset=s;
  progress(s);
  if(resume) start();
}
$('seek').oninput=()=>jump(Number($('seek').value));
function followScore(s) {
  const {ticks,pages,intro}=current.chart;
  const x=s/seconds(current)*ticks.at(-1);
  const bar=Math.min(ticks.length-2,ticks.findLastIndex(v=>v<=x));
  const first=bar-bar%8, left=ticks[first], right=ticks[first+8]??ticks.at(-1);
  if(page!==first) {
    page=first;
    $('scoreTitle').textContent=current.name;
    $('cueNote').textContent=current.note;
    const grid=ticks.slice(first,first+9).map(v=>'M'+(v-left)+' 0v260').join('');
    $('roll').setAttribute('viewBox','0 0 '+(right-left)+' 260');
    $('roll').innerHTML='<path class="grid" d="'+grid+'"/>'+pages[first/8].map(d=>'<path d="'+esc(d)+'"/>').join('');
    $('scrub').min=left;
    $('scrub').max=right;
    $('measures').replaceChildren();
    for(let i=first;i<Math.min(first+8,ticks.length-1);i++) {
      const b=document.createElement('button');
      b.textContent=i+1;
      b.style.flex=ticks[i+1]-ticks[i];
      b.onclick=()=>goBar(i);
      $('measures').append(b);
    }
    $('backPage').disabled=!first;
    $('nextPage').disabled=first+8>=ticks.length-1;
  }
  $('paper').style.setProperty('--headAt',(x-left)/(right-left)*100+'%');
  $('scrub').value=x;
  const label=(bar<intro?'Intro ':'Bar ')+(bar+1)+' / '+(ticks.length-1);
  if($('measure').textContent!==label) {
    $('measure').textContent=label;
    $('scrub').setAttribute('aria-valuetext',label);
    [...$('measures').children].forEach((b,i)=>b.setAttribute('aria-current',i===bar-first));
  }
  if(voices[solo].getAttribute('aria-pressed')!=='true') {
    voices.forEach((b,i)=>b.setAttribute('aria-pressed',i===solo));
    $('roll').dataset.part=solo;
  }
}
function goBar(index) {
  const {ticks}=current.chart;
  jump(ticks[index]/ticks.at(-1)*seconds(current)+0.00001);
}
voices.forEach((b,i)=>b.onclick=()=>jump(position(),i));
$('scrub').oninput=()=>jump(Number($('scrub').value)/current.chart.ticks.at(-1)*seconds(current));
$('backPage').onclick=()=>goBar(page-8);
$('nextPage').onclick=()=>goBar(page+8);
// Use the actual recording's loop, also when soloing a part. Restore the
// listener's repeat setting when leaving the score or playing the opening.
let previewRepeat=false;
function endPreview() {
  if(previewRepeat) setLoop(false);
  previewRepeat=false;
}
$('opening')?.addEventListener('click',()=>{
  stop();
  endPreview();
  offset=0;
  start();
});
$('refrain').onclick=()=>jump(current.loopStart/22050);
$('hearLoop')?.addEventListener('click',()=>{
  stop();
  const {ticks,intro}=current.chart;
  const bar=Math.max(intro,ticks.length-3);
  offset=seconds(current)*ticks[bar]/ticks.at(-1);
  if(!loop) {
    previewRepeat=true;
    setLoop(true);
  }
  start();
});
$('scorePlay').onclick=()=>$('play').click();
$('exitScore').onclick=()=>score.close();
score.onclose=()=>{endPreview();if(solo) jump(position(),0);};
$('download').onclick=async()=>{
  const t=current;
  const filename=t.name+'.wav';
  try {
    const wav=new Blob([await recording(t)],{type:'audio/wav'});
    const link=document.createElement('a');
    link.href=URL.createObjectURL(wav);
    link.download=filename;
    link.click();
    setTimeout(()=>URL.revokeObjectURL(link.href),30000);
  } catch { notify('Could not open this WAV.'); }
};
$('play').onclick=()=>{
  if(source||pending||sequence) {
    // A tap can beat the interrupted context's statechange event.
    const interrupted=!pending && context.state!=='running';
    stop();
    if(!interrupted) return;
  }
  start();
};
$('loop').onclick=()=>{previewRepeat=false;setLoop(!loop);};
$('random').onclick=()=>{
  const pool=shown.length>1?shown.filter(t=>t!==current):shown;
  select(pool[Math.floor(Math.random()*pool.length)]);
};
$('prev').onclick=()=>step(-1);
$('next').onclick=()=>step(1);
$('save').onclick=()=>toggleStar(current);
$('allCries').onclick=()=>collection('cries');
$('mute').onclick=()=>volume(Number($('volume').value)>0?0:lastVolume);
$('volume').oninput=event=>volume(Number(event.target.value));
$('list').onclick=event=>{
  const button=event.target.closest('button');
  if(!button) return;
  const item=shown[button.dataset.index];
  if(button.classList.contains('heart')) toggleStar(item);
  else select(item);
};
$('help').onclick=()=>dialog.showModal();
dialog.querySelector('button').onclick=()=>dialog.close();
for(const b of tabs) b.onclick=()=>collection(b.dataset.tab);
$('search').oninput=list;
$('filter').onchange=list;
$('sort').onchange=list;
document.addEventListener('keydown',e=>{
  if(dialog.open || e.ctrlKey || e.metaKey || e.altKey) return;
  if(e.target.matches('input, select')) {
    if(e.key==='Escape') {e.target.blur();e.preventDefault();}
    return;
  }
  if(e.key==='/') { e.preventDefault();$('search').focus();$('search').select();return; }
  const id={' ':'play',arrowleft:'prev',arrowright:'next',f:'save',l:'loop',m:'mute',r:'random','?':'help'}[e.key.toLowerCase()];
  if(id && !e.repeat) {e.preventDefault();$(id).click();}
});
document.querySelectorAll('[data-icon]').forEach(b=>b.innerHTML=icon(b.dataset.icon));
volume(65);
counts();
const requested=catalog.find(t=>t.id===location.hash.slice(1));
if(requested) {
  collection(tabOf(requested));
  current=requested;
} else if(location.hash==='#effects' && effects.length) {
  collection('effects');
} else if(location.hash==='#routes' && music.some(t=>t.group==='MN · Routes')) {
  collection('music','MN · Routes');
} else if(location.hash==='#games' && music.some(t=>t.group==='MN · Minigames & Casino')) {
  collection('music','MN · Minigames & Casino');
} else {
  collection(music[0]?.chart?'music':'cries');
}
select(current,false);
