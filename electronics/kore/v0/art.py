"""kore board finish: black solder mask, white silk, ENIG, and the silkscreen art.

    python3 art.py        (after vcad export + models3d.py; patches kore.kicad_pcb in place)

Everything here is board graphics (gr_*), drawn in top-view coordinates; back-side items
are mirrored by KiCad. Art only goes where place.py left room:
  back  X 0.8..12, Y 9..31   (left of the bracket arms, under DRAM0) -> the KORE wordmark
  back  X 2..10,   Y 30..38  -> the core emblem: 8 ticks = 8 cores, the 4 + 4 split marked
  back  X 64.8..69 Y 6..37   -> the spec strip
  both  Y 39.6..40.3 above the fingers -> pin markers
"""
import math, os, re, sys, uuid

HERE = os.path.dirname(os.path.abspath(__file__))
PCB = os.path.join(HERE, 'kore.kicad_pcb')
TAG = 'a7700000-'      # every art item's uuid starts with this, so a rerun can strip them

STACKUP = '''		(stackup
			(layer "F.SilkS" (type "Top Silk Screen") (color "White"))
			(layer "F.Paste" (type "Top Solder Paste"))
			(layer "F.Mask" (type "Top Solder Mask") (color "Black") (thickness 0.01))
			(layer "F.Cu" (type "copper") (thickness 0.035))
			(layer "dielectric 1" (type "core") (color "FR4 natural") (thickness 1.06) (material "FR4") (epsilon_r 4.4) (loss_tangent 0.02))
			(layer "B.Cu" (type "copper") (thickness 0.035))
			(layer "B.Mask" (type "Bottom Solder Mask") (color "Black") (thickness 0.01))
			(layer "B.Paste" (type "Bottom Solder Paste"))
			(layer "B.SilkS" (type "Bottom Silk Screen") (color "White"))
			(copper_finish "ENIG")
			(dielectric_constraints no)
			(edge_connector bevelled)
		)
'''
W = 0.15     # silk stroke


def uid():
    return TAG + str(uuid.uuid4())[9:]


def text(s, x, y, size, layer, rot=0, bold=False, th=None, just=''):
    th = th or max(0.12, size * (0.2 if bold else 0.13))
    mir = layer.startswith('B.')
    j = ' '.join(w for w in (just, 'mirror' if mir else '') if w)
    j = f' (justify {j})' if j else ''
    return (f'\t(gr_text "{s}" (at {x:.3f} {y:.3f} {rot:g}) (layer "{layer}") (uuid "{uid()}")'
            f' (effects (font (size {size:g} {size:g}) (thickness {th:.3f}){" (bold yes)" if bold else ""}){j}))')


def line(a, b, layer, w=W):
    return f'\t(gr_line (start {a[0]:.3f} {a[1]:.3f}) (end {b[0]:.3f} {b[1]:.3f}) (stroke (width {w}) (type solid)) (layer "{layer}") (uuid "{uid()}"))'


def circle(c, r, layer, w=W, fill=False):
    return (f'\t(gr_circle (center {c[0]:.3f} {c[1]:.3f}) (end {c[0] + r:.3f} {c[1]:.3f}) (stroke (width {w}) (type solid))'
            f' (fill {"solid" if fill else "none"}) (layer "{layer}") (uuid "{uid()}"))')


def arc_ticks(c, r0, r1, n, layer, a0=-90, w=W):
    out = []
    for k in range(n):
        a = math.radians(a0 + 360 * k / n)
        out.append(line((c[0] + r0 * math.cos(a), c[1] + r0 * math.sin(a)),
                        (c[0] + r1 * math.cos(a), c[1] + r1 * math.sin(a)), layer, w))
    return out


def emblem(c, layer):
    """the core: a die square inside two rings, 8 core ticks (4 big long, 4 little short), 'k' at the centre"""
    out = [circle(c, 3.4, layer, 0.2), circle(c, 2.75, layer, 0.1)]
    for k in range(8):
        a = math.radians(-90 + 45 * k + 22.5)
        r1 = 3.4 if k < 4 else 3.1                  # 4x A76 reach the outer ring, 4x A55 stop short
        out.append(line((c[0] + 2.75 * math.cos(a), c[1] + 2.75 * math.sin(a)),
                        (c[0] + (r1 + 0.9) * math.cos(a), c[1] + (r1 + 0.9) * math.sin(a)), layer, 0.25 if k < 4 else 0.15))
    s = 1.45
    sq = [(c[0] - s, c[1] - s), (c[0] + s, c[1] - s), (c[0] + s, c[1] + s), (c[0] - s, c[1] + s)]
    out += [line(sq[i], sq[(i + 1) % 4], layer, 0.15) for i in range(4)]
    out.append(text('k', c[0], c[1] - 0.15, 2.0, layer, bold=True))
    return out


def corner_marks(box, layer, l=1.2):
    x0, y0, x1, y1 = box
    out = []
    for (x, y, dx, dy) in ((x0, y0, 1, 1), (x1, y0, -1, 1), (x0, y1, 1, -1), (x1, y1, -1, -1)):
        out += [line((x, y), (x + dx * l, y), layer, 0.12), line((x, y), (x, y + dy * l), layer, 0.12)]
    return out


def art():
    B, F = 'B.SilkS', 'F.SilkS'
    g = []
    # back: wordmark, vertical, reading bottom-to-top on the back
    g += corner_marks((1.2, 9.6, 11.6, 30.6), B)
    g.append(text('KORE', 5.6, 20.1, 4.6, B, rot=90, bold=True))
    g.append(text('v0  ·  RK3588', 9.9, 20.1, 1.0, B, rot=90))
    g += emblem((6.2, 34.6), B)
    # back: spec strip along the right edge (seen from the back it is the left edge)
    g.append(text('muni  ·  kore v0  ·  RK3588 8C · 6 TOPS  ·  16 GB LPDDR5  ·  64 GB eMMC', 67.7, 20.6, 0.55, B, rot=90))
    g.append(text('Jetson SO-DIMM 260 pin map  ·  GbE  ·  PCIe 3.0 x4  ·  rev A  ·  2026-12', 66.7, 20.6, 0.55, B, rot=90))
    # pin markers above the fingers (odd pins on the front, even on the back)
    x1 = 34.175 - 32.25
    g += [text('1', x1 + 0.2, 39.9, 0.8, F), text('259', x1 + 65.5, 39.9, 0.8, F)]
    g += [text('2', x1 + 0.45, 39.9, 0.8, B), text('260', x1 + 65.5, 39.9, 0.8, B)]
    g += [line((x1, 40.35), (x1 + 3.0, 40.35), F, 0.12), line((x1 + 0.25, 40.35), (x1 + 3.25, 40.35), B, 0.12)]
    # front: small wordmark in the top-left band, plate holes labelled
    return g


def free_check(items):
    """warn if a text/emblem box lands on a placed part's pads (rough: by footprint position)"""
    t = open(PCB).read()
    hits = []
    for m in re.finditer(r'\n\t\(footprint "[^"]+"\n\t\t\(layer "(B|F)\.Cu"\)\n(?:.*\n){0,3}?\t\t\(at ([\-\d\.]+) ([\-\d\.]+)', t):
        side, x, y = m.group(1), float(m.group(2)), float(m.group(3))
        for name, s, (x0, y0, x1, y1) in items:
            if s == side and x0 <= x <= x1 and y0 <= y <= y1:
                hits.append((name, side, x, y))
    return hits


def main():
    t = open(PCB).read()
    if '(stackup' not in t:
        t = t.replace('\t(setup\n', '\t(setup\n' + STACKUP, 1)
    t = '\n'.join(l for l in t.split('\n') if TAG not in l)
    # the edge connector's designator would print across the fingers: move it to the fab layer
    t = re.sub(r'(\(property "Reference" "J_EDGE"\n\t\t\t\(at [^\n]*\n\t\t\t\(layer )"F\.SilkS"', r'\1"F.Fab"', t)
    block = '\n'.join(art())
    k = t.rstrip().rfind(')')
    t = t[:k].rstrip() + '\n' + block + '\n)\n'
    open(PCB, 'w').write(t)
    hits = free_check([('wordmark', 'B', (1.2, 9.6, 11.6, 30.6)), ('emblem', 'B', (2.0, 30.4, 10.4, 38.8)),
                       ('spec', 'B', (65.8, 2.0, 68.4, 41.0))])
    print('art: black mask, ENIG, silk art placed' + (f'; parts under art: {hits}' if hits else ''))


if __name__ == '__main__':
    main()
