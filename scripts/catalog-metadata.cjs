const fs=require('fs');
function enrich(catalog, text) {
 const traders=['Prapor','Therapist','Fence','Skier','Peacekeeper','Mechanic','Ragman','Jaeger','Ref','Lightkeeper','BTR Driver'];
 const sections=text.split(/<div class="wds-tab__content[^"]*">/).slice(1);
 if(sections.length!==traders.length) throw Error('Trader section layout changed');
 const maps=['Ground Zero','Customs','Woods','Interchange','Factory','Shoreline','Reserve','Lighthouse','Streets of Tarkov','The Lab','Terminal'];
 for(const entry of catalog.entries.filter(e=>e.kind==='Mission')) {
  const title=entry.key.slice(6);const token='[[header]]'.replace('header',title);
  const index=sections.findIndex(s=>s.includes('| '+token) || s.includes('| [['+title+'|'));
  if(index<0) throw Error('Unknown trader '+title);
  entry.trader=traders[index];
  entry.maps=maps.filter(map=>entry.objectives.some(o=>o.toLowerCase().includes(map.toLowerCase())));
 }
 if(fs.existsSync('data/mission-unlocks.json')) {
  const unlocks=new Map(JSON.parse(fs.readFileSync('data/mission-unlocks.json','utf8')).missions.map(m=>[m.title,m]));
  for(const entry of catalog.entries.filter(e=>e.kind==='Mission')) {
   const unlock=unlocks.get(entry.key.slice(6));
   if(unlock) {entry.tier=unlock.tier;entry.unlock_order=unlock.unlock_order;entry.prerequisites=unlock.prerequisites;}
  }
 }
 return catalog;
}
module.exports=enrich;
if(require.main===module) {
 const c=enrich(JSON.parse(fs.readFileSync('data/catalog.json','utf8')),fs.readFileSync('data/wiki/Quests.wikitext','utf8'));
 fs.writeFileSync('data/catalog.json',JSON.stringify(c,null,2)+'\n');
 console.log('Trader assignments:',c.entries.filter(e=>e.trader).length);
}
