import json,re
d=json.load(open('lx/n.vcad')); F=d['pcb']['footprints']; F=F if isinstance(F,list) else list(F.values())
print(len(F),F[0]['properties'].keys(),len(F[0]['properties'].get('kicad_mod','')), F[0]['properties'].get('kicad_mod','')[:200])
b=json.load(open('s3.json')); print(b.keys())
T=open('/tmp/rose_pwr/electronics/nerv/nerv.loon').read()
pl=set(re.findall(r'EcadPlace(?:Back)? "([^"]+)"',T)); refs={f['ref'] for f in F}
print('unplaced',sorted(refs-pl)); print('placed but gone',sorted(pl-refs))
s=d['schematic']; print(s.keys()); 
fr={str(f['ref']):f['footprintName'] for f in F}; json.dump(fr,open('fpnames.json','w'))
print(len([1 for f in F if not f['properties'].get('kicad_mod')]),'without kicad_mod')
