# make the board's parts, footprints and nets match lx/n.vcad: called from sync.py
import json,os,tempfile,pcbnew,shutil
def run(b,ex):
    d=json.load(open(ex)); FP=[f for f in d['pcb']['footprints'] if not f['ref'].startswith('NERV_')]; cur={f.GetReference():f for f in b.GetFootprints()}; want={f['ref']:f for f in FP}
    nets=d['schematic']['nets']; nm={}
    for n in (nets.items() if isinstance(nets,dict) else [(x['name'],x['pins']) for x in nets]):
        for q in n[1]: nm[q if isinstance(q,str) else '.'.join(map(str,q))]=n[0]
    have={str(k) for k in b.GetNetsByName().keys()}
    for n in set(nm.values()):
        if n not in have: b.Add(pcbnew.NETINFO_ITEM(b,n))
    N={str(k):v for k,v in b.GetNetsByName().items()}
    gone=[r for r in cur if r not in want and not r.startswith('NERV_') and not r.startswith('H') and not r.startswith('LOGO') and r!='REF**']; tmp=tempfile.mkdtemp(); add=[];chg=[]
    for r in gone: b.Delete(cur[r])
    for r,f in want.items():
        name=f['properties']['footprint_id'] if 'footprint_id' in f['properties'] else f['footprintName']; short=name.split(':')[-1]
        old=cur.get(r)
        if old and r!='J1' and str(old.GetFPID().GetLibItemName())==short: g=old
        else:
            lib=f'{tmp}/{r}.pretty'; os.mkdir(lib); open(f'{lib}/{short}.kicad_mod','w').write(f['properties']['kicad_mod']); g=pcbnew.FootprintLoad(lib,short)
            assert g,(r,short)
            g.SetReference(r); g.SetFPID(pcbnew.LIB_ID(name.split(':')[0],short)); b.Add(g); (chg if old else add).append(r)
            if old: b.Delete(old)
        g.SetValue(f['value']); un=[]
        for p in g.Pads():
            k=f'{r}.{p.GetNumber()}'
            if k in nm: p.SetNet(N[nm[k]])
            elif p.GetNumber() and p.GetNetname() and not p.GetNetname().startswith('unconnected'): un.append((k,p.GetNetname())); p.SetNetCode(0)
        if un: print('CLEARED',un)
    shutil.rmtree(tmp); print('parts gone',gone,'added',add,'changed',chg)
