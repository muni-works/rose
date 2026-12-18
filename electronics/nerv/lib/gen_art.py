"""nerv silkscreen and finish art (spine look, Cam 2026-12-17). Writes ART_* footprints into nerv.pretty and the
[EcadArt ...] block into nerv.loon. Label spots are searched clear of the courtyards in place/place_120.json.
    python3 lib/gen_art.py   (after place/place.py --write)"""
import json, os, sys
HERE = os.path.dirname(os.path.abspath(__file__)); NERV = os.path.dirname(HERE)
sys.path.insert(0, os.path.join(NERV, 'place')); import place as P
BEGIN, END = ';; ---- art (lib/gen_art.py)', ';; ---- end art'

def fp(name, body):
    open(os.path.join(NERV, 'nerv.pretty', name + '.kicad_mod'), 'w').write(
        '(footprint "%s" (version 20240108) (generator "gen_art") (layer "F.Cu") (attr board_only exclude_from_pos_files exclude_from_bom)\n'
        '  (property "Reference" "%s" (at 0 0) (layer "F.Fab") hide (effects (font (size 0.5 0.5) (thickness 0.08))))\n'
        '  (property "Value" "%s" (at 0 0) (layer "F.Fab") hide (effects (font (size 0.5 0.5) (thickness 0.08))))\n%s)\n' % (name, name, name, body))

def text(t, layer, h, w=None, bold=True, mirror=False, x=0, y=0, rot=0):
    th = h * (0.18 if bold else 0.12)
    j = ' (justify mirror)' if mirror else ''
    return '  (fp_text user "%s" (at %.2f %.2f %g) (layer "%s") (effects (font (size %g %g) (thickness %.3f)%s)%s))\n' % (
        t, x, y, rot, layer, h, w or h, th, ' bold' if bold else '', j)

def main():
    d = json.load(open(os.path.join(NERV, 'place', 'place_120.json'))); W, H = d['W'], d['H']
    import subprocess, tempfile, xml.etree.ElementTree as ET
    with tempfile.NamedTemporaryFile(suffix='.xml') as f:
        subprocess.run(['/Applications/KiCad/KiCad.app/Contents/MacOS/kicad-cli', 'sch', 'export', 'netlist', '--format', 'kicadxml', '-o', f.name, os.path.join(NERV, 'nerv.kicad_sch')], check=True, capture_output=True)
        fpn = {c.get('ref'): c.findtext('footprint') for c in ET.parse(f.name).getroot().iter('comp')}
    boxes = {'F': [], 'B': []}
    for ref, (x, y, a, s) in d['placed'].items():
        b = P.box(P.courtyard_pads(fpn[ref])[0], x, y, a)
        if s == 'B': b = (2 * x - b[2], b[1], 2 * x - b[0], b[3])
        for side in (('F', 'B') if ref in P.THT or 'thru_hole' in open(P.fp_path(fpn[ref])).read() else (s,)):
            boxes[side].append(b)
    def free(side, x, y, w, h, m=0.3):
        b = (x - w / 2, y - h / 2, x + w / 2, y + h / 2)
        if b[0] < 1 or b[1] < 1 or b[2] > W - 1 or b[3] > H - 1: return False
        return not any(P.overlap(b, o, m) for o in boxes[side])
    def spot(side, x, y, w, h):
        for r in [i * 0.25 for i in range(120)]:
            for dx, dy in ((0, 0), (0, -r), (0, r), (-r, 0), (r, 0), (-r, -r), (r, -r), (-r, r), (r, r)):
                if free(side, x + dx, y + dy, w, h): return x + dx, y + dy
        return None
    art, miss = [], []
    def label(name, t, x, y, h=1.0, side='F', rot=0, wf=1.0):
        w = len(t) * h * wf * 0.95 + 0.3; hh = h * 1.4
        if rot: w, hh = hh, w
        p = spot(side, x, y, w, hh)
        if not p: miss.append(name); return
        fp(name, text(t, side + '.SilkS', h, w=h * wf, mirror=(side == 'B'), rot=rot))
        boxes[side].append((p[0] - w / 2, p[1] - hh / 2, p[0] + w / 2, p[1] + hh / 2))
        art.append('[EcadArt "%s" "nerv:%s" %.2f %.2f 0.0]' % (name, name, p[0], p[1]))
    # port legends: inboard of each connector, big and bold (the shell hides the board; these are for the bench)
    for name, t, x, y in (('ART_LARM', 'L ARM', 22, 37.5), ('ART_LLEG', 'L LEG', 22, 69.5), ('ART_RARM', 'R ARM', 98, 37.5),
                          ('ART_RLEG', 'R LEG', 98, 69.5), ('ART_PACK', 'PACK 48V', 36.5, 72.0), ('ART_NECK', 'NECK', 74.5, 54.5), ('ART_USB', 'USB', 14, 11.0)):
        label(name, t, x, y, 1.2)
    label('ART_BTNS', 'PWR MODE PAIR', 26.5, 7.6, 0.8, wf=0.7)
    label('ART_STOP', 'STOP', 51.5, 7.6, 0.8)
    label('ART_HEAD', 'HEAD PoE', 89.6, 20.0, 1.2, rot=90)
    # pin-1 (+48 V) keys: a filled triangle at each XT30/XT90 + pin, so a reversed lead is obvious on the bench
    fp('ART_PLUS', '  (fp_poly (pts (xy -0.7 0.6) (xy 0.7 0.6) (xy 0 -0.6)) (stroke (width 0.1) (type solid)) (fill solid) (layer "F.SilkS"))\n' + text('+', 'F.SilkS', 1.0, x=1.4))
    for ref, (x, y) in (('J11', (20.5, 42.0)), ('J12', (20.5, 57.5)), ('J13', (99.5, 42.0)), ('J14', (99.5, 57.5)), ('J15', (74.5, 57.5)), ('J1', (61.5, 40.0))):
        p = spot('F', x, y, 3.2, 1.6)
        if p:
            art.append('[EcadArt "ART_PLUS_%s" "nerv:ART_PLUS" %.2f %.2f 0.0]' % (ref, p[0], p[1])); boxes['F'].append((p[0] - 1.6, p[1] - 0.8, p[0] + 1.6, p[1] + 0.8))
        else: miss.append('ART_PLUS_' + ref)
    # back: nerv logotype in exposed ENIG copper (no net, mask opened) in the largest clear area, and the edge map
    best = None
    for gx in range(10, int(W) - 10):
        for gy in range(8, int(H) - 8):
            for w in (40, 34, 28, 22, 18, 15, 12):
                if free('B', gx, gy, w, w * 0.32, 0.8):
                    if not best or w > best[2]: best = (gx, gy, w)
                    break
    if best:
        gx, gy, w = best; h = w * 0.22
        body = text('nerv', 'B.Cu', h, mirror=True) + text('nerv', 'B.Mask', h, mirror=True)
        fp('ART_LOGO', body)
        art.append('[EcadArt "ART_LOGO" "nerv:ART_LOGO" %d %d 0.0]' % (gx, gy))
        label('ART_TAG', 'rose  spinal cord  v1  2026-12', gx, gy + h * 0.9 + 1.2, 0.8, 'B')
    else:
        miss.append('ART_LOGO')
    p = os.path.join(NERV, 'nerv.loon'); src = open(p).read()
    block = '\n'.join([BEGIN, ';; silkscreen + finish art, generated. Finish: matte black mask, white silk, ENIG (LAYOUT_NOTES).'] + art + [END]) + '\n'
    src = src[:src.index(BEGIN)] + block + src[src.index(END) + len(END) + 1:] if BEGIN in src else src.rstrip('\n') + '\n\n' + block
    open(p, 'w').write(src)
    print('art %d placed; logo %s; missed: %s' % (len(art), best, ' '.join(miss) or 'none'))

if __name__ == '__main__':
    main()
