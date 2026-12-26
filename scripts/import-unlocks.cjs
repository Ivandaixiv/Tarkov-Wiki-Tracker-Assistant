const fs=require('fs');
(async()=>{
 const catalog=JSON.parse(fs.readFileSync('data/catalog.json','utf8'));const entries=catalog.entries.filter(e=>e.kind==='Mission');const result=[];
 for(let offset=0;offset<entries.length;offset+=40){
  const titles=entries.slice(offset,offset+40).map(e=>e.key.slice(6));
  const params=new URLSearchParams({action:'query',prop:'revisions',rvprop:'ids|content',rvslots:'main',format:'json',titles:titles.join('|')});
  const body=await (await fetch('https://escapefromtarkov.fandom.com/api.php?'+params)).json();if(body.error)throw Error(JSON.stringify(body.error));
  for(const page of Object.values(body.query.pages)){
   const revision=page.revisions?.[0];const text=revision?.slots?.main?.['*']||'';const box=text.match(/\{\{Infobox quest([^]*?)\n\}\}/i)?.[1]||'';
   const field=name=>box.match(new RegExp('^\\|'+name+'\\s*=([^]*?)(?=\\n\\||$)','mi'))?.[1]?.trim()||'';
   const tier=field('LL requirement');const order=field('LL quests');
   result.push({title:page.title,revision:revision?.revid,tier:/^\d+$/.test(tier)?Number(tier):null,unlock_order:/^\d+$/.test(order)?Number(order):null,prerequisites:[...field('previous').matchAll(/\[\[([^\]|]+)/g)].map(m=>m[1]),raw:{tier,order}});
  }
 }
 fs.writeFileSync('data/mission-unlocks.json',JSON.stringify({retrieved_at:new Date().toISOString(),source:'https://escapefromtarkov.fandom.com',missions:result},null,2)+'\n');
 const byTitle=new Map(result.map(m=>[m.title,m]));let count=0;
 for(const entry of entries){const m=byTitle.get(entry.key.slice(6));if(!m)continue;entry.tier=m.tier;entry.unlock_order=m.unlock_order;entry.prerequisites=m.prerequisites;if(m.tier!==null)count++;}
 fs.writeFileSync('data/catalog.json',JSON.stringify(catalog,null,2)+'\n');console.log('Missions with explicit trader-tier data:',count,'/',entries.length);console.log(result.slice(0,5));
})().catch(e=>{console.error(e);process.exitCode=1;});
