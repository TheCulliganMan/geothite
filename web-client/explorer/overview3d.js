// Native survey assets are accepted only when every map and weather variant
 // matches the exact current 2D Guide contract AND the native readback receipt.
const identityKeys = ['source','packSha256','catalogSha256','contentSha256','hostedVersion','terrainDates','hours','tilePixels'];
const stable = v => Array.isArray(v) ? '['+v.map(stable).join(',')+']' : v && typeof v==='object'
  ? '{'+Object.keys(v).sort().map(k=>JSON.stringify(k)+':'+stable(v[k])).join(',')+'}' : JSON.stringify(v);
const same = (a,b) => stable(a)===stable(b);
const digest = value => typeof value==='string' && /^[0-9a-f]{64}$/.test(value);
const positive = value => Number.isSafeInteger(value) && value>0;
const coordinate = value => Number.isSafeInteger(value) && value>=0;
const dimensions = (view,part)=>positive(part.width)&&positive(part.height)&&coordinate(part.x)&&coordinate(part.y)&&
  part.x+part.width<=view.width&&part.y+part.height<=view.height;
const overlap = (a,b)=>a.x<b.x+b.width&&b.x<a.x+a.width&&a.y<b.y+b.height&&b.y<a.y+a.height;

export function checkedOverview(sidecar, manifest) {
  const capture=manifest?.capture;
  if (!capture || capture.tilePixels!==16 || !Array.isArray(manifest.maps) || !manifest.maps.length ||
      !sidecar || sidecar.schema!==1 || sidecar.renderer!=='native-orthographic-north-up' ||
      !digest(sidecar.executableSha256) ||
      identityKeys.some(k => sidecar.identity?.[k]===undefined || !same(sidecar.identity[k],capture[k]))) return null;
  const all=sidecar.maps;
  const binding={source:capture.source,packSha256:capture.packSha256,executableSha256:sidecar.executableSha256};
  if(!all || typeof all!=='object' || Object.keys(all).length!==manifest.maps.length) return null;
  const ids=new Set();
  const witnessed=new Map();
  for(const view of manifest.maps) {
    if (!view || typeof view.id!=='string' || ids.has(view.id) || !positive(view.width) || !positive(view.height) ||
        !Array.isArray(view.sections) || !view.sections.length ||
        view.sections.some((s,i)=>!s || typeof s.map!=='string' || !s.map || !dimensions(view,s) ||
          view.sections.slice(0,i).some(t=>overlap(s,t)))) return null;
    ids.add(view.id);
    const periods=['day','night','snow-day','snow-night'].filter(p=>view[p]?.file);
    if(!periods.includes('day') || !periods.includes('night') || periods.includes('snow-day')!==periods.includes('snow-night') ||
       !Object.hasOwn(all,view.id) || !all[view.id] || Object.keys(all[view.id]).length!==periods.length) return null;
    for(const p of periods) {
      const season=p.startsWith('snow-')?'snow':'green';
      const date=capture.terrainDates?.[season], hour=capture.hours?.[p.replace(/^snow-/,'')];
      if(!date || !Number.isInteger(hour) || hour<0 || hour>23) return null;
      const row=all[view.id][p];
      if(!row || !digest(row.sha256) ||
         row.file!==`overview3d-${view.id}-${p}-${row.sha256}.png` ||
         row.width!==view.width*capture.tilePixels || row.height!==view.height*capture.tilePixels ||
         !Array.isArray(row.sections) || row.sections.length!==view.sections.length) return null;
      for (const [i,s] of row.sections.entries()) {
        const source=view.sections[i];
        if(!s || ['map','x','y','width','height'].some(k=>s[k]!==source[k]) || !digest(s.imageSha256)) return null;
        const proof=s.receipt;
        const core=[s.width,s.height], pixels=core.map(v=>v*capture.tilePixels);
        if (!proof || proof.map!==s.map || proof.hour!==hour || !same(proof.date,date) ||
            proof.projection!=='native-orthographic-north-up' || !same(proof.origin,[0,0]) ||
            !same(proof.coreSize,core) || !same(proof.sourceGrid,core.map(v=>v*2)) ||
            !same(proof.pixels,pixels) || !same(proof.binding,binding) ||
            proof.imageSha256!==s.imageSha256) return null;
        const key=stable([s.map,season,hour]);
        // A repeated native source/time must refer to the SAME immutable image,
        // not two captures with contradictory bounds or bytes.
        const signature=stable([s.imageSha256,core]);
        if(witnessed.has(key) && witnessed.get(key)!==signature) return null;
        witnessed.set(key,signature);
      }
    }
  }
  return all;
}

/** Mode selection is strict: 3D may not quietly substitute classic art. */
export function overviewRow(view,period,nativeOverviews,render='2d') {
  if (render==='3d') return nativeOverviews?.[view.id]?.[period] ?? null;
  return view[period] ?? null;
}
