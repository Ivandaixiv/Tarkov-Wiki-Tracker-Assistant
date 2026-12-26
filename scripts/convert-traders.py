from pathlib import Path
from PIL import Image
import json,hashlib
folder=Path('data/traders')
manifest=json.loads((folder/'manifest.json').read_text())
for entry in manifest:
    with Image.open(folder/(entry['id']+'.source')) as source:
        image=source.convert('RGBA')
        image.thumbnail((160,160),Image.Resampling.LANCZOS)
        target=folder/(entry['id']+'.png')
        image.save(target,optimize=True)
        entry['width'],entry['height']=image.size
        entry['sha256']=hashlib.sha256(target.read_bytes()).hexdigest()
        entry['bytes']=target.stat().st_size
(folder/'manifest.json').write_text(json.dumps(manifest,indent=2)+'\n')
print('PNG portraits:',len(manifest),'encoded bytes:',sum(e['bytes'] for e in manifest))
