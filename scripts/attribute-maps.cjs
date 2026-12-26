const fs=require('fs');
(async()=>{
 const manifest=JSON.parse(fs.readFileSync('data/maps/manifest.json','utf8'));
 let text='# Bundled offline reference maps\n\nRetrieved 2026-12-26 from Escape from Tarkov Wiki file pages. Map artwork remains credited to its creators. File pages and their histories provide original authorship and reuse information. Game content belongs to its respective owners.\n\nMaps were converted from CDN WebP thumbnails to PNG and proportionally resized to at most 2048 pixels on either axis. No objective markers were generated. Source URLs, revisions, dimensions, hashes, and metadata are recorded in manifest.json.\n\n';
 for(const m of manifest){
  const params=new URLSearchParams({action:'parse',prop:'wikitext',format:'json',page:'File:'+m.file});
  const body=await (await fetch('https://escapefromtarkov.fandom.com/api.php?'+params)).json();
  fs.writeFileSync('data/maps/'+m.id+'.attribution.txt',body.parse?.wikitext?.['*']||'See '+m.source);
  text+='- '+m.name+': ['+m.file+']('+m.source+')\n';
 }
 text+='\nRefresh (development only): node scripts/discover-maps.cjs; node scripts/download-maps.cjs; python scripts/convert-maps.py; node scripts/generate-map-assets.cjs; cargo fmt. Python requires Pillow only for asset preparation; the installed application needs neither Python nor Node. Inspect source selection and attribution when refreshing.\n';
 fs.writeFileSync('data/maps/ATTRIBUTION.md',text);
 let s=fs.readFileSync('data/ATTRIBUTION.md','utf8').replace('No images are bundled.','Offline reference maps are now bundled; see the map-source manifest and map attribution below.');
 s+='\n## Offline map artwork\n\n'+text.replace('# Bundled offline reference maps','Bundled offline reference maps');
 fs.writeFileSync('data/ATTRIBUTION.md',s);
})().catch(e=>{console.error(e);process.exitCode=1;});
