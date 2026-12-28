// Website-only shell refresh: no generated Dex data, media, game, worker, or API change.
import assert from 'node:assert/strict';
import { createHash } from 'node:crypto';
import { readFile, writeFile, readdir, rename, lstat } from 'node:fs/promises';
import { join, resolve } from 'node:path';
const sha=bytes=>createHash('sha256').update(bytes).digest('hex');
const navGuide=/<a\b[^>]*\bdata-section=["']maps["'][^>]*>/gi;
const title=/<title>[^<]*<\/title>/i;
const description=/<meta\b[^>]*\bname=["']description["'][^>]*>/i;
const templateStart=/<template\b[^>]*\bid=["']guide-page["'][^>]*>/gi;
function exactTemplate(html) {
 const starts=[...html.matchAll(templateStart)];
 assert.equal(starts.length,1,'Expected one inert Dex guide template');
 const end=html.lastIndexOf('</template>');
 assert.ok(end>starts[0].index,'Missing guide template end');
 return html.slice(starts[0].index,end+'</template>'.length);
}
export function refreshDexShell(canonical,page) {
 assert.ok(canonical.includes('id="pokedex"'),'Expected canonical Northstar shell');
 assert.equal([...canonical.matchAll(templateStart)].length,0,'Canonical shell unexpectedly contains a Dex page');
 const wrapperTitle=page.match(title)?.[0];
 assert.ok(wrapperTitle,'Missing Dex title');
 const wrapperDescription=page.match(description)?.[0];
 const template=exactTemplate(page);
 const anchors=[...canonical.matchAll(navGuide)];
 assert.equal(anchors.length,1,'Canonical shell requires exactly one Guide link');
 const html=canonical.replace(navGuide,anchor=>{
   assert.match(anchor,/\bhref=["'][^"']+["']/i);
   return anchor.replace(/\bhref=["'][^"']+["']/i,'href="/#maps"');
 }).replace(title,()=>wrapperTitle)
   .replace(description,tag=>wrapperDescription||tag)
   .replace('</body>',()=>template+'\n</body>');
 assert.equal(exactTemplate(html),template,'Generated Dex template changed');
 assert.equal([...html.matchAll(navGuide)].length,1);
 assert.match([...html.matchAll(navGuide)][0][0],/\bhref="\/#maps"/);
 return html;
}
export async function refreshStagedSite(root,check=false) {
 root=resolve(root);
 const home=join(root,'index.html'), dex=join(root,'pokedex');
 const canonical=await readFile(home,'utf8');
 const species=await readdir(join(dex,'species'),{withFileTypes:true});
 const entries=species.filter(x=>x.name.endsWith('.html'));
 assert.ok(entries.length,'No species pages');
 assert.ok(entries.every(x=>x.isFile()),'Unexpected non-regular species HTML');
 const list=['index.html','moves.html','state-fair.html',...entries.map(x=>'species/'+x.name).sort()];
 const planned=[];
 for(const name of list) {
   const file=join(dex,name), meta=await lstat(file);
   assert.ok(meta.isFile()&&!meta.isSymbolicLink(),'Expected regular staged page '+name);
   const before=await readFile(file,'utf8'),after=refreshDexShell(canonical,before);
   planned.push({file,name,before,after,templateSha256:sha(exactTemplate(before)),changed:before!==after});
 }
 // Validate every page before writing any page. Only run on isolated staging copy.
 if(check)assert.ok(planned.every(x=>!x.changed),'Stale Dex shell pages: '+planned.filter(x=>x.changed).map(x=>x.name).join(', '));
 else for(const item of planned.filter(x=>x.changed)){
   await writeFile(item.file+'.nav-next',item.after,{flag:'wx'});
   await rename(item.file+'.nav-next',item.file);
 }
 const result={pages:planned.length,species:entries.length,changed:planned.filter(x=>x.changed).length,
   canonicalSha256:sha(canonical),files:planned.map(x=>({path:'pokedex/'+x.name,beforeSha256:sha(x.before),afterSha256:sha(x.after),templateSha256:x.templateSha256,changed:x.changed}))};
 return result;
}
if(import.meta.main) {
 const [root,flag]=process.argv.slice(2);
 assert.ok(root&&(!flag||flag==='--check'),'Usage: node refresh-northstar-dex-shell.mjs ISOLATED_SITE_ROOT [--check]');
 console.log(JSON.stringify(await refreshStagedSite(root,flag==='--check'),null,2));
}
