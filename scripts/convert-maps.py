from pathlib import Path
from PIL import Image
import json, hashlib
folder=Path('data/maps')
manifest=json.loads((folder/'manifest.json').read_text())
for entry in manifest:
    source=folder/(entry['id']+'.source')
    with Image.open(source) as original:
        image=original.convert('RGB')
        image.thumbnail((2048,2048),Image.Resampling.LANCZOS)
        target=folder/(entry['id']+'.png')
        image.save(target,optimize=True)
        entry['width'],entry['height']=image.size
        entry['sha256']=hashlib.sha256(target.read_bytes()).hexdigest()
        entry['bytes']=target.stat().st_size
(folder/'manifest.json').write_text(json.dumps(manifest,indent=2)+'\n')
print('Converted',len(manifest),'maps; total encoded bytes:',sum(e['bytes'] for e in manifest))
