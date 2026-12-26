const fs=require('fs');
(async()=>{
 fs.mkdirSync('data/maps',{recursive:true});const manifest=[];
 for(const source of JSON.parse(fs.readFileSync('data/map-sources.json','utf8'))){
  if(!source.files.length)continue;
  const name=source.files[0];
  const params=new URLSearchParams({action:'query',prop:'imageinfo',iiprop:'url|extmetadata',iiurlwidth:'2048',format:'json',titles:'File:'+name});
  const b=await (await fetch('https://escapefromtarkov.fandom.com/api.php?'+params)).json();
  const info=Object.values(b.query.pages)[0].imageinfo[0];
  const r=await fetch(info.thumburl||info.url);if(!r.ok)throw Error('Download '+name+': '+r.status);
  const bytes=Buffer.from(await r.arrayBuffer());const id=source.name.toLowerCase().replaceAll(' ','-');
  fs.writeFileSync('data/maps/'+id+'.source',bytes);
  manifest.push({name:source.name,id,file:name,source:info.descriptionurl,image_url:info.url,revision:source.revision,metadata:info.extmetadata,retrieved_at:new Date().toISOString()});
 }
 fs.writeFileSync('data/maps/manifest.json',JSON.stringify(manifest,null,2)+'\n');console.log('Downloaded '+manifest.length+' source maps');
})().catch(e=>{console.error(e);process.exitCode=1;});
