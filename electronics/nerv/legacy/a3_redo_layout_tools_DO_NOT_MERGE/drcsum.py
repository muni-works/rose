import json,sys,collections
d=json.load(open(sys.argv[1]+'/drc.json')); s=collections.Counter()
for v in d['violations']:
    if v['severity']=='error' or v['type'] in('hole_to_hole','holes_co_located','hole_clearance'): s[(v['type'],v['description'].split('(')[-1][:60],' / '.join(sorted(i['description'][:44]+' @%.1f,%.1f'%(i['pos']['x'],i['pos']['y']) for i in v['items'])))]+=1
for k,n in s.most_common(int(sys.argv[2]) if len(sys.argv)>2 else 40): print(n,*k)
