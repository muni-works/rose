"""Courtyard area census for nerv v0.3: sum of courtyard bounding boxes per group, vs the outline.
    python3 place/area.py   (after build.sh)"""
import os, re, subprocess, sys, tempfile, collections, xml.etree.ElementTree as ET
HERE = os.path.dirname(os.path.abspath(__file__)); V03 = os.path.dirname(HERE)
KI = '/Applications/KiCad/KiCad.app/Contents/SharedSupport/footprints'
LIBS = {'nerv': os.path.join(V03, 'nerv.pretty'), 'art': os.path.join(V03, '..', 'art.pretty')}

def fp_path(fp):
    lib, name = fp.split(':', 1)
    d = LIBS.get(lib, os.path.join(KI, lib + '.pretty'))
    return os.path.join(d, name + '.kicad_mod')

def courtyard(fp):
    t = open(fp_path(fp)).read()
    xs, ys = [], []
    for m in re.finditer(r'\((fp_line|fp_rect|fp_poly|fp_circle)(.*?)\(layer "F\.CrtYd"\)', t, re.S):
        body = m.group(2)
        for x, y in re.findall(r'\((?:start|end|xy|center) ([-\d.]+) ([-\d.]+)\)', body):
            xs.append(float(x)); ys.append(float(y))
    if not xs:   # no courtyard: pads bbox + 0.25
        for x, y, w, h in re.findall(r'\(pad .*?\(at ([-\d.]+) ([-\d.]+).*?\(size ([\d.]+) ([\d.]+)\)', t, re.S):
            x, y, w, h = map(float, (x, y, w, h)); xs += [x - w / 2 - .25, x + w / 2 + .25]; ys += [y - h / 2 - .25, y + h / 2 + .25]
    return (max(xs) - min(xs), max(ys) - min(ys)) if xs else (0, 0)

def comps(sch):
    with tempfile.NamedTemporaryFile(suffix='.xml') as f:
        subprocess.run(['/Applications/KiCad/KiCad.app/Contents/MacOS/kicad-cli', 'sch', 'export', 'netlist', '--format', 'kicadxml', '-o', f.name, sch], check=True, capture_output=True)
        r = ET.parse(f.name).getroot()
    for c in r.iter('comp'):
        ref = c.get('ref'); fp = c.findtext('footprint') or ''; val = c.findtext('value') or ''
        if ref.startswith('PF') or not fp:
            continue
        yield ref, fp, val

if __name__ == '__main__':
    rows = []
    for ref, fp, val in comps(os.path.join(V03, 'nerv.kicad_sch')):
        w, h = courtyard(fp)
        rows.append((ref, fp, val, w, h, w * h))
    tot = collections.Counter()
    for ref, fp, val, w, h, a in rows:
        tot['DNP' if val.startswith('DNP') else 'fitted'] += a
        if 'R80' <= ref <= 'R82' and ref.startswith('R8') and len(ref) == 3:
            pass
    big = sorted(rows, key=lambda r: -r[5])[:30]
    for r in big:
        print('%-5s %6.1f mm2  %5.1f x %4.1f  %s' % (r[0], r[5], r[3], r[4], r[1].split(':')[1][:48]))
    print('fitted courtyard sum %.0f mm2, DNP %.0f mm2; 110x46 one side %.0f, both sides %.0f' % (tot['fitted'], tot['DNP'], 110 * 46, 2 * 110 * 46))
    import json; json.dump(rows, open(os.path.join(HERE, 'area.json'), 'w'))
