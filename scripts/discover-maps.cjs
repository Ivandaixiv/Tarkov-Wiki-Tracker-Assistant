const fs=require('fs');
(async()=>{
 const names=['Ground Zero','Customs','Woods','Interchange','Factory','Shoreline','Reserve','Lighthouse','Streets of Tarkov','The Lab','Terminal'];const out=[];
 for(const name of names){
  const body=await (await fetch('https://escapefromtarkov.fandom.com/api.php?action=parse&prop=wikitext|revid&format=json&page='+encodeURIComponent(name))).json();
  const text=body.parse?.wikitext?.['*']||''; const section=text.match(/==\s*Maps\s*==([^]*?)(?=\n==[^=]|$)/i)?.[1]||'';
  const files=[...section.matchAll(/(?:\[\[)?File:([^\]|\n]+)/g)].map(m=>m[1]);
  out.push({name,revision:body.parse?.revid,files});
 }
 fs.writeFileSync('data/map-sources.json',JSON.stringify(out,null,2)+'\n');console.log(out);
})().catch(e=>{console.error(e);process.exitCode=1;});
