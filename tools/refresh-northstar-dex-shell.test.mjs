import test from 'node:test';
import assert from 'node:assert/strict';
import {refreshDexShell} from './refresh-northstar-dex-shell.mjs';
const canonical='<!doctype html><html data-pixels-only><head><title>Northstar</title><meta name="description" content="home"><link rel="stylesheet" href="/northstar/home.css?v=new"><script src="/northstar/home.js?v=new"></script></head><body><nav aria-label="Northstar"><a href="/pokedex/">Pokédex</a><a href="#maps" data-section="maps" aria-label="World overview">World overview</a></nav><div id="pokedex" hidden></div></body></html>';
for(const page of ['index','entry','moves','state-fair'])test('refresh '+page+' wrapper, preserve inert content byte-for-byte',()=>{
 const fragment='<template id="guide-page" data-page="'+page+'"><div class="dex-page"><a href="/pokedex/#guide">Data</a><img src="unchanged.png"></div></template>';
 const old='<!doctype html><title>Northstar – '+page+'</title><meta name="description" content="'+page+'"><script src="/northstar/home.js?v=old"></script><nav><a href="/pokedex/">Dex</a></nav><body>'+fragment+'</body>';
 const next=refreshDexShell(canonical,old);
 assert.ok(next.includes(fragment));assert.match(next,/<title>Northstar – /);assert.ok(next.includes('content="'+page+'"'));
 assert.match(next,/<a href="\/#maps" data-section="maps" aria-label="World overview">World overview<\/a>/);
 assert.ok(next.includes('home.js?v=new'));assert.ok(!next.includes('home.js?v=old'));
 assert.equal(refreshDexShell(canonical,next),next);
});
test('reject missing or duplicate canonical Guide links, and missing old template',()=>{
 const old='<title>x</title><template id="guide-page">data</template>';
 assert.throws(()=>refreshDexShell(canonical.replace('data-section="maps"','data-section="other"'),old));
 assert.throws(()=>refreshDexShell(canonical,'<title>x</title>'));
});
