// Optional native survey assets are accepted only when every map and weather
// variant matches the exact current 2D Guide contract. Never silently substitute.
const identityKeys = ['source','packSha256','catalogSha256','contentSha256','hostedVersion','terrainDates','hours','tilePixels'];
const stable = v => Array.isArray(v) ? '['+v.map(stable).join(',')+']' : v && typeof v==='object'
  ? '{'+Object.keys(v).sort().map(k=>JSON.stringify(k)+':'+stable(v[k])).join(',')+'}' : JSON.stringify(v);
export function checkedOverview(sidecar, manifest) {
  if (!sidecar || sidecar.schema!==1 || sidecar.renderer!=='native-orthographic-north-up' ||
      !/^[0-9a-f]{64}$/.test(sidecar.executableSha256||'') ||
      identityKeys.some(k => sidecar.identity?.[k]===undefined || stable(sidecar.identity[k])!==stable(manifest.capture[k]))) return null;
  const all=sidecar.maps;
  if(!all || Object.keys(all).length!==manifest.maps.length) return null;
  for(const view of manifest.maps) {
    const periods=['day','night','snow-day','snow-night'].filter(p=>view[p]?.file);
    if(!all[view.id] || Object.keys(all[view.id]).length!==periods.length) return null;
    for(const p of periods) {
      const row=all[view.id][p];
      if(!row || !/^[0-9a-f]{64}$/.test(row.sha256||'') ||
         row.file!==`overview3d-${view.id}-${p}-${row.sha256}.png` ||
         row.width!==view.width*manifest.capture.tilePixels || row.height!==view.height*manifest.capture.tilePixels ||
         !Array.isArray(row.sections) || row.sections.length!==view.sections.length ||
         row.sections.some((s,i)=>['map','x','y','width','height'].some(k=>s[k]!==view.sections[i][k]))) return null;
    }
  }
  return all;
}
