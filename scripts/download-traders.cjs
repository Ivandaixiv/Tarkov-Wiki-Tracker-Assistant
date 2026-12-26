const fs=require('fs');
(async()=>{
 const names=['Prapor','Therapist','Fence','Skier','Peacekeeper','Mechanic','Ragman','Jaeger','Ref','Lightkeeper','BTR Driver'];
 const params=new URLSearchParams({action:'query',prop:'imageinfo',iiprop:'url|size|extmetadata',iiurlwidth:'160',format:'json',titles:names.map(name=>'File:'+name+' Portrait.png').join('|')});
 const data=await (await fetch('https://escapefromtarkov.fandom.com/api.php?'+params)).json();
 fs.mkdirSync('data/traders',{recursive:true});const manifest=[];
 for(const name of names){
  const page=Object.values(data.query.pages).find(page=>page.title.toLowerCase()===('File:'+name+' Portrait.png').toLowerCase());
  const info=page?.imageinfo?.[0];if(!info)throw Error('Missing portrait '+name);
  const response=await fetch(info.thumburl||info.url);if(!response.ok)throw Error(response.status);
  const id=name.toLowerCase().replaceAll(' ','-');fs.writeFileSync('data/traders/'+id+'.source',Buffer.from(await response.arrayBuffer()));
  manifest.push({name,id,file:page.title,source:info.descriptionurl,image_url:info.url,metadata:info.extmetadata,retrieved_at:new Date().toISOString()});
 }
 fs.writeFileSync('data/traders/manifest.json',JSON.stringify(manifest,null,2)+'\n');console.log('Saved',manifest.length,'portraits');
})().catch(error=>{console.error(error);process.exitCode=1;});
