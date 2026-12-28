const fs=require('fs');
const number=v=>{if(v===null||v===undefined||String(v).trim()==='')return null;const n=Number(String(v).replace('%',''));return Number.isFinite(n)?n:null;};
(async()=>{
 const response=await fetch('https://www.eft-ammo.com/');if(!response.ok)throw Error(response.status);
 const html=await response.text();const raw=JSON.parse(html.match(/<script[^>]+id="__NEXT_DATA__"[^>]*>([^]*?)<\/script>/)[1]).props.pageProps.results;
 const ammo=[];
 for(const [caliber,rows] of Object.entries(raw))for(const row of rows){
  ammo.push({name:row.name,caliber,damage:String(row.damage),damage_total:number(row.damageInt),penetration:number(row.penValue),speed:number(row.initialSpeed),accuracy_percent:number(row.accuracy),effective_distance:number(row.effDist),max_headshot_distance:number(row.maxHsDist),subsonic:Boolean(row.subsonic),fragmentation_percent:number(row.fragChange),recoil:number(row.recoil),armor:[1,2,3,4,5,6].map(c=>number(row['class'+c])),wiki:row.wikiLink||''});
 }
 if(ammo.length<150||new Set(ammo.map(a=>a.caliber+':'+a.name)).size!==ammo.length)throw Error('Unexpected ammo snapshot');
 if(ammo.some(a=>a.armor.some(v=>v!==null&&(!Number.isInteger(v)||v<0||v>6))))throw Error('Unexpected armor rating');
 // Headset values are a fixed, manually checked 2026-12-26 snapshot, not refreshed by this script.
 // Numeric transcription from the graphic linked on the headset page, inspected manually.
 const headsets=[
 ['Peltor ComTac VI',63,5],['Peltor ComTac V',59,5],['Ops-Core FAST RAC',59,5],['Peltor ComTac 4 Hybrid',59,2],['MSA Sordin Supreme',59,2],['Peltor Tactical Sport',57,3],["Walker's XCEL 500BT",55,3],['Peltor ComTac 2',55,3],['OPSMEN Earmor M32',55,2],["Walker's Razor",53,4],['Liberator HP 2.0',53,3],['GSSh-01 active headset',53,1],['No headset',45,1]
 ].map(([name,range_m,ambience_rating])=>({name,range_m,ambience_rating}));
 const snapshot={retrieved_at:new Date().toISOString(),site_version:html.replace(/<[^>]*>/g,'').match(/EFT-AMMO\s*v([0-9.]+)/)?.[1]||'unreported',ammo_source:'https://www.eft-ammo.com/',headset_source:'https://www.eft-ammo.com/headsets-table',headset_graphic:'https://eft-ammo.b-cdn.net/assets/headsets.jpg',headset_graphic_sha256:'1d03ed13917b917b211d20b9448a8bcba5d193ee99568c352a872e4dadfb028d',headset_snapshot_date:'2026-12-26',ammo,headsets};
 fs.mkdirSync('data/reference',{recursive:true});fs.writeFileSync('data/reference/stats.json',JSON.stringify(snapshot,null,2)+'\n');console.log('Saved',ammo.length,'ammunition types,',Object.keys(raw).length,'calibers,',headsets.length,'headset comparisons');
})().catch(e=>{console.error(e);process.exitCode=1;});
