const fs = require('node:fs');
const path = require('node:path');
const base = 'https://escapefromtarkov.fandom.com';
function clean(s) {
 return s.replace(/<!--[^]*?-->/g,'').replace(/\[\[([^\]]+)\]\]/g,(_,s)=>s.split('|').pop()).replace(/<br\s*\/?\s*>/gi,' ').replace(/<[^>]*>/g,'').replace(/'{2,}/g,'').replace(/&nbsp;/g,' ').replace(/&amp;/g,'&').replace(/\{\{[^}]*\}\}/g,'').trim();
}
function lines(s) {return s.split('\n').map(s=>clean(s.replace(/^\*+\s*/,''))).filter(Boolean);}
async function run() {
 fs.mkdirSync('data/wiki',{recursive:true});
 const pages = {};
 for (const title of ['Quests','Hideout']) {
  const url = base+'/api.php?action=parse&prop=wikitext|revid&format=json&page='+encodeURIComponent(title);
  const r = await fetch(url); if(!r.ok) throw Error(r.status);
  const body = await r.json(); if(body.error) throw Error(JSON.stringify(body.error));
  pages[title] = body.parse.wikitext['*'];
  fs.writeFileSync('data/wiki/'+title+'.wikitext',pages[title]);
  pages[title+'Revision'] = body.parse.revid;
 }
 const entries=[];
 for(const row of pages.Quests.split(/\n\|-\s*\n/)) {
  const m=row.match(/^\|\s*\[\[([^\]]+)\]\]\s*\n\|[^\n]*\n([^]*?)(?=^\|)/m);
  if(!m) continue;
  const name=clean(m[1].split('|').pop());
  const objectives=lines(m[2]); if(!objectives.length) throw Error('Missing objectives: '+name);
  entries.push({key:'quest:'+m[1].split('|')[0],kind:'Mission',title:name,location:'',source:base+'/wiki/'+encodeURIComponent(m[1].split('|')[0].replaceAll(' ','_')),notes:'',objectives});
 }
 const modules=[];
 for(const table of pages.Hideout.matchAll(/\{\|[^]*?\n\|\}/g)) {
  const text=table[0]; const heading=text.match(/!\s*colspan\s*=\s*4\s*\|([^\n]*)/i); if(!heading) continue;
  const module=clean(heading[1].split(/<br/i)[0]); modules.push(module);
  for(const row of text.split(/\n\|-\s*\n/)) {
   const m=row.match(/^!\s*(\d+)\s*\n\|[^\n]*\n?([^]*?)(?=^\|)/m); if(!m) continue;
   const objectives=lines(m[2]); if(!objectives.length) throw Error('Missing requirements: '+module+' '+m[1]);
   entries.push({key:'hideout:'+module+':'+m[1],kind:'Construction',title:module+' - Level '+m[1],location:module,source:base+'/wiki/Hideout',notes:'Requirements can include alternatives and optional steps. Read the complete list before collecting items.',objectives});
  }
 }
 if(entries.filter(e=>e.kind==='Mission').length<300 || entries.filter(e=>e.kind==='Construction').length<50) throw Error('Incomplete extraction');
 if(new Set(entries.map(e=>e.key)).size!==entries.length) throw Error('Duplicate source keys');
 const catalog={retrieved_at:new Date().toISOString(),source:base,license:'CC BY-NC-SA',license_url:'https://www.fandom.com/licensing',revisions:{Quests:pages.QuestsRevision,Hideout:pages.HideoutRevision},entries};
 require('./catalog-metadata.cjs')(catalog, pages.Quests);
 fs.writeFileSync('data/catalog.json',JSON.stringify(catalog,null,2)+'\n');
 console.log(JSON.stringify({missions:entries.filter(e=>e.kind==='Mission').length,levels:entries.filter(e=>e.kind==='Construction').length,modules},null,2));
}
run().catch(e=>{console.error(e);process.exitCode=1;});
