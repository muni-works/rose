"""nerv (85x56) placement, adapted from limb-controller/v03. Was: nerv v0.3 placement feasibility: anchors by hand, the rest packed (greedy, both sides).

    python3 place/place.py W [H] [--write]     e.g. place/place.py 115 46

Packs every footprint in nerv.kicad_sch (fitted and DNP, so the DNP options keep their land)
onto a W x H outline. Top side first; parts allowed on the back (BACK_OK) fall back to it.
Through-hole parts block both sides. Reports what could not be placed. With --write it
replaces the placement block of nerv.loon. Pattern follows ../place.py (v0.2) with a back side.
"""
import json, math, os, re, sys
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from area import comps, fp_path

HERE = os.path.dirname(os.path.abspath(__file__)); V03 = os.path.dirname(HERE)
W = float(sys.argv[1]) if len(sys.argv) > 1 else 120.0
H = float(sys.argv[2]) if len(sys.argv) > 2 and not sys.argv[2].startswith('-') else 75.0
MARGIN, GAP = 0.6, 0.35
BEGIN, END = ';; ---- placement (place/place.py)', ';; ---- end placement'
THT = {'J1', 'J11', 'J12', 'J13', 'J14', 'J3', 'H1', 'H2', 'H3', 'H4'}
BACK_NO = {'U7', 'L1', 'L4', 'Q1', 'Q2', 'Q3', 'F1', 'C7'}   # C7: 10.5 mm can stays on top (Cam)   # heat stays on top
RAILS = {'GND', '+3V3', '+5V', 'VDDA', 'VBUS48', 'VIN', 'VIN_F'}

def anchors(W, H):
    """nerv 120x75 spine layout (Cam 2026-12-17). Top = shell edge. The 48 V spine runs up the centre:
    J1 pack -> F1 -> Q1 ideal diode, flanked by Q2/Q3 hot-swap like a vertebra. Limb ports branch off both
    sides as mirrored rows (connector, FET B, FET A, TPS48111, shunt toward the spine). MCU top-left
    (brain stem under the UI), PoE + RJ45 top-right. Neck port beside the pack."""
    X = 54.0                                          # spine centre
    a = {
        'J3': ('T', 14.0, 'F'), 'SW2': ('T', 22.0, 'F'), 'SW3': ('T', 26.5, 'F'), 'SW4': ('T', 31.0, 'F'),
        'D30': ('T', 36.0, 'F'), 'D31': ('T', 39.5, 'F'), 'D32': ('T', 43.0, 'F'), 'D33': ('T', 46.5, 'F'),
        'SW1': ('T', 51.5, 'F'),
        'J1': ('B', X, 'F'), 'J15': ('B', 74.0, 'F'),
        'F1': (X, 33.3, 90, 'F'), 'Q1': (X, 16.5, 90, 'F'), 'Q2': (X - 12.5, 16.5, 90, 'F'), 'Q3': (X + 12.5, 16.5, 90, 'F'),
        'U7': (26.0, 20.0, 0, 'F'),
        'H1': (3.5, 3.5, 0, 'F'), 'H2': (W - 3.5, 3.5, 0, 'F'), 'H3': (3.5, H - 3.5, 0, 'F'), 'H4': (W - 3.5, H - 3.5, 0, 'F'),
        # back, left edge between H1 and the L arm port: aux I/O (JST GH) and the ELRS RX, cables leave the same way
        'J4': ('L', 14.0, 'B'), 'M1': ('L', 25.5, 'B'),
        'C7': (44.8, 32.4, 90, 'F'),                 # input bulk can on top beside F1 (no cans on the back, Cam)
        # neck block above its port
        # SPI CAN controllers spread into the free top-right (was the RJ45 corner): left half was the routing choke
        'U18': (104.0, 22.0, 0, 'F'), 'U19': (92.0, 22.0, 0, 'F'), 'U20': (80.0, 22.0, 0, 'F'),
        # their decoupling (shared rails, so the packer can't tell which IC they serve): 3V3 + 5V beside each
        'C35': (103.0, 26.3, 0, 'F'), 'C38': (105.4, 26.3, 0, 'F'), 'C36': (91.0, 26.3, 0, 'F'), 'C39': (93.4, 26.3, 0, 'F'),
        'C37': (79.0, 26.3, 0, 'F'), 'C40': (81.4, 26.3, 0, 'F'),
        # T1 MDI: CMC by the neck GH-10, CM termination node right beside it (TI 9.2.1.1)
        'L4': (79.2, 63.2, 90, 'F'), 'C88': (75.4, 62.2, 90, 'F'), 'R46': (75.4, 65.2, 90, 'F'),
        'Q25': (72.5, 52.0, 0, 'F'), 'Q15': (72.5, 45.5, 0, 'F'), 'U15': (72.5, 49.0, 0, 'B'),
    }
    rows = {1: ('L', 43.0), 2: ('L', 59.8), 3: ('R', 43.0), 4: ('R', 59.8)}      # port n: L/R arm, L/R leg
    for n, (side, y) in rows.items():
        a['J1%d' % n] = (side, y, 'F')
        m = (lambda x: x) if side == 'L' else (lambda x: W - x)
        r = 0 if side == 'L' else 180
        a['Q2%d' % n] = (m(22.0), y, 90 + r, 'F'); a['Q1%d' % n] = (m(28.0), y, 90 + r, 'F')
        a['U1%d' % n] = (m(34.5), y, r, 'F'); a['RS1%d' % n] = (m(34.5), y - 7.0, r, 'F')
    return a

# power planes (LAYOUT_NOTES stackup: In3 = power split, In4 = GND + 3V3). Higher priority fills first.
POURS = [
    '[EcadPour "VBUS48" "In3.Cu"]',                                # full In3: keeps the layer trace-free (8L)
    '[EcadPourRect "+3V3" "In4.Cu" 0.4 0.4 119.6 74.6 4]',         # In4 all +3V3 (GND planes: In1, B)
]

def courtyard_pads(fp):
    t = open(fp_path(fp)).read()
    xs, ys = [], []
    for m in re.finditer(r'\((fp_line|fp_rect|fp_poly|fp_circle)(.*?)\(layer "F\.CrtYd"\)', t, re.S):
        pts = [(float(x), float(y)) for x, y in re.findall(r'\((?:start|end|xy|center) ([-\d.]+) ([-\d.]+)\)', m.group(2))]
        if m.group(1) == 'fp_circle' and len(pts) == 2:
            (cx, cy), (ex, ey) = pts; r = math.hypot(ex - cx, ey - cy); pts = [(cx - r, cy - r), (cx + r, cy + r)]
        for x, y in pts:
            xs.append(x); ys.append(y)
    pads = {}
    for num, x, y in re.findall(r'\(pad "([^"]*)" \w+ \w+\s*\(at ([-\d.]+) ([-\d.]+)', t):
        pads.setdefault(num, (float(x), float(y)))
    for x, y, w, h in re.findall(r'\(pad "[^"]*" \w+ \w+\s*\(at ([-\d.]+) ([-\d.]+)[^)]*\)\s*\(size ([\d.]+) ([\d.]+)', t):
        x, y, w, h = map(float, (x, y, w, h)); m = max(w, h) / 2 + 0.25   # courtyard must cover every pad (Bel RJ45's didn't)
        if xs: xs += [x - m, x + m]; ys += [y - m, y + m]
    if xs and (max(xs) - min(xs) < 0.5 or max(ys) - min(ys) < 0.5):
        xs, ys = [-3.5, 3.5], [-3.5, 3.5]      # mounting holes: courtyard circle parsed flat
    if not xs:
        px = [p[0] for p in pads.values()] or [0]; py = [p[1] for p in pads.values()] or [0]
        xs, ys = [min(px) - 1, max(px) + 1], [min(py) - 1, max(py) + 1]
    return (min(xs), min(ys), max(xs), max(ys)), pads

def rot(p, a):
    r = math.radians(a); return (p[0] * math.cos(r) - p[1] * math.sin(r), p[0] * math.sin(r) + p[1] * math.cos(r))

def box(cy, x, y, a):
    pts = [rot(p, a) for p in ((cy[0], cy[1]), (cy[2], cy[1]), (cy[2], cy[3]), (cy[0], cy[3]))]
    return (x + min(p[0] for p in pts), y + min(p[1] for p in pts), x + max(p[0] for p in pts), y + max(p[1] for p in pts))

def overlap(a, b, g=GAP):
    return not (a[2] + g <= b[0] or b[2] + g <= a[0] or a[3] + g <= b[1] or b[3] + g <= a[1])

def inside(b):
    e = 1e-6
    return b[0] >= MARGIN - e and b[1] >= MARGIN - e and b[2] <= W - MARGIN + e and b[3] <= H - MARGIN + e

def edge_place(cy, pads, edge, along, flush=False):
    pc = (sum(p[0] for p in pads.values()) / len(pads), sum(p[1] for p in pads.values()) / len(pads))
    cc = ((cy[0] + cy[2]) / 2, (cy[1] + cy[3]) / 2)
    out = {'L': (-1, 0), 'R': (1, 0), 'T': (0, -1), 'B': (0, 1)}[edge]
    a = max((0, 90, 180, 270), key=lambda a: sum(d * o for d, o in zip(rot((cc[0] - pc[0], cc[1] - pc[1]), a), out)))
    b = box(cy, 0, 0, a)
    E = -0.25 if flush else MARGIN   # connectors: body face flush with the edge (courtyard is body + 0.25)
    if edge == 'L': x, y = E - b[0], along - (b[1] + b[3]) / 2
    elif edge == 'R': x, y = W - E - b[2], along - (b[1] + b[3]) / 2
    elif edge == 'T': x, y = along - (b[0] + b[2]) / 2, E - b[1]
    else: x, y = along - (b[0] + b[2]) / 2, H - E - b[3]
    return round(x, 2), round(y, 2), a

def main():
    sch = os.path.join(V03, 'nerv.kicad_sch')
    import subprocess, tempfile, xml.etree.ElementTree as ET
    with tempfile.NamedTemporaryFile(suffix='.xml') as f:
        subprocess.run(['/Applications/KiCad/KiCad.app/Contents/MacOS/kicad-cli', 'sch', 'export', 'netlist', '--format', 'kicadxml', '-o', f.name, sch], check=True, capture_output=True)
        root = ET.parse(f.name).getroot()
    parts = {}
    for c in root.iter('comp'):
        ref, fp = c.get('ref'), c.findtext('footprint') or ''
        if fp and not ref.startswith('PF'):
            parts[ref] = [fp, c.findtext('value') or '', {}]
    for net in root.iter('net'):
        for n in net.iter('node'):
            if n.get('ref') in parts:
                parts[n.get('ref')][2][n.get('pin')] = net.get('name')
    fps = {r: courtyard_pads(p[0]) for r, p in parts.items()}
    for r, p in parts.items():                 # any drilled pad (pins, pegs, thermal vias) blocks both sides
        if 'thru_hole' in open(fp_path(p[0])).read():
            THT.add(r)
    placed, boxes = {}, {'F': {}, 'B': {}}

    def put(ref, x, y, a, side):
        placed[ref] = (x, y, a, side)
        b = box(fps[ref][0], x, y, a)
        if side == 'B':                      # mirrored about x on the back: same box extent after flip
            b = (2 * x - b[2], b[1], 2 * x - b[0], b[3])
        sides = ('F', 'B') if ref in THT else (side,)
        for s in sides:
            boxes[s][ref] = b
        return b

    for ref, sp in anchors(W, H).items():
        if ref not in parts:
            continue
        if isinstance(sp[0], str):
            x, y, a = edge_place(*fps[ref], sp[0], sp[1], ref.startswith('J') and ref not in ('J4', 'J15')); side = sp[2]
        else:
            x, y, a, side = sp
        b = put(ref, x, y, a, side)
        if not inside(b):
            print('anchor outside:', ref, [round(v, 1) for v in b])
    # shield frame: only its strips block (MCU and passives inside)
    if 'SH1' in placed:
        x, y = placed['SH1'][:2]; w, h, t = 12.0, 10.0, 1.05
        del boxes['F']['SH1']
        boxes['F'].update({'SH1#t': (x - w - .25, y - h - .25, x + w + .25, y - h + t), 'SH1#b': (x - w - .25, y + h - t, x + w + .25, y + h + .25),
                           'SH1#l': (x - w - .25, y - h - .25, x - w + t, y + h + .25), 'SH1#r': (x + w - t, y - h - .25, x + w + .25, y + h + .25)})
    # U10 escape keep-out: nothing else (so no decoupling/stitch vias) in the pad exit columns. F: the ring
    # just outside the pads; B: under the pad rows and the exit ring. Caps go inside the ring on the back.
    if 'U10' in placed:
        x, y = placed['U10'][:2]; a, bq, c = 6.4, 8.9, 11.2
        for s, inner in (('F', bq), ('B', a)):
            boxes[s].update({'U10#t': (x - c, y - c, x + c, y - inner), 'U10#b': (x - c, y + inner, x + c, y + c),
                             'U10#l': (x - c, y - inner, x - inner, y + inner), 'U10#r': (x + inner, y - inner, x + c, y + inner)})
    # fanout room: a keep-out ring round the fine-pitch ICs on their own side (their pins escape outward)
    FAN = {'U7': 0.8, 'U21': 0.5}
    for r, m in FAN.items():
        if r in placed:
            s0 = placed[r][3]; b = boxes[s0][r]
            boxes[s0][r + '#fan'] = (b[0] - m, b[1] - m, b[2] + m, b[3] + m)
    other = {'F': 'B', 'B': 'F'}
    FINE = {'U7', 'U18', 'U19', 'U20', 'U21'}     # fine-pitch: no IC stacked on the other side
    for s in 'FB':                            # ICs never stacked over ICs on the other side (no via room for either)
        for a in [k for k in boxes[s] if k in FINE]:
            for b in [k for k in boxes[other[s]] if k.startswith('U') and '#' not in k]:
                if s == 'F' and overlap(boxes[s][a], boxes[other[s]][b], 0):
                    print('anchor IC stack: %s (F) over %s (B)' % (a, b))
    for s in 'FB':
        ks = list(boxes[s])
        for i, a in enumerate(ks):
            for b in ks[i + 1:]:
                if {a.split('#')[0], b.split('#')[0]} <= {'SH1', 'U10'} or a.split('#')[0] == b.split('#')[0]:
                    continue
                if overlap(boxes[s][a], boxes[s][b], 0):
                    print("anchor overlap %s: %s %s %s %s" % (s, a, b, [round(v,1) for v in boxes[s][a]], [round(v,1) for v in boxes[s][b]]))

    if 'J20' in placed:                       # nothing on F over the hat header (no sandwich, its fanout needs both sides)
        b = boxes['B']['J20']; boxes['F']['J20#keep'] = (b[0] - 1.0, b[1] - 1.0, b[2] + 1.0, b[3] + 1.0)

    boxes['B']['LOGO#keep'] = (24.0, 29.5, 50.0, 37.5)   # back: clear patch for the exposed-gold nerv logotype (lib/gen_art.py)
    boxes['F']['BTNS#keep'] = (19.5, 6.6, 33.5, 8.6)     # top: silk strip under SW2-4 for the PWR MODE PAIR legend

    def pin_world(ref, pin):
        x, y, a, side = placed[ref]
        p = fps[ref][1].get(pin, (0, 0)); q = rot(p, a)
        return (x - q[0], y + q[1]) if side == 'B' else (x + q[0], y + q[1])

    def cost(ref, x, y, a, side):
        c = 0.0
        for pin, net in parts[ref][2].items():
            if net in RAILS or net.startswith('unconnected'):
                continue
            p = fps[ref][1].get(pin, (0, 0)); q = rot(p, a)
            here = (x - q[0], y + q[1]) if side == 'B' else (x + q[0], y + q[1])
            others = [pin_world(o, p2) for o in placed for p2, n2 in parts[o][2].items() if n2 == net]
            if others:
                c += min(math.dist(here, o) for o in others)
        return c + (3.0 if side == 'B' else 0.0)       # prefer the top

    def deg(r):
        return sum(1 for n in parts[r][2].values() if n not in RAILS)
    # clusters: every passive belongs to one IC and is placed right after it, round it. Owner = the active part
    # sharing the most non-rail nets; rail-only parts (decoupling) go to the nearest active part declared before
    # them in nerv.loon (the loon keeps each IC's support parts in its section).
    order = re.findall(r'\[(?:part|c|cfp|r|rfp) "([^"]+)"', open(os.path.join(V03, 'nerv.loon')).read())
    PASSIVE = re.compile(r'^(C|R|L|FB|D|TH)\d')
    active = lambda r: r in parts and not PASSIVE.match(r) and not r.startswith(('H', 'SH'))
    owner = {}
    for i, r in enumerate(order):
        if r not in parts or not PASSIVE.match(r) or r in placed:
            continue
        mine = {n for n in parts[r][2].values() if n not in RAILS and not n.startswith('unconnected')}
        cand = [(sum(1 for n in parts[o][2].values() if n in mine), -abs(order.index(o) - i), o) for o in parts if active(o) and o in order]
        best_c = max(cand) if cand else None
        if best_c and best_c[0] > 0:
            owner[r] = best_c[2]
        else:
            prev = [o for o in order[:i][::-1] if active(o)]
            if prev:
                owner[r] = prev[0]
    kids = {}
    for r, o in owner.items():
        kids.setdefault(o, []).append(r)
    prio = lambda r: (0 if r.startswith('L') else 1 if any('BST' in n or '_SW' in n for n in parts[r][2].values()) else 2 if r.startswith('C') else 3)
    for o in kids:
        kids[o].sort(key=lambda r: (prio(r), order.index(r)))
    area = lambda r: -(fps[r][0][2] - fps[r][0][0]) * (fps[r][0][3] - fps[r][0][1])
    todo = []
    for o in sorted((r for r in placed if r in kids), key=area):          # anchored ICs: their clusters first
        todo += [k for k in kids[o] if k not in placed]
    for r in sorted((r for r in parts if r not in placed and r not in owner), key=lambda r: (area(r), -deg(r))):
        todo.append(r)
        todo += [k for k in kids.get(r, []) if k not in placed]
    seen = set(); todo = [r for r in todo if not (r in seen or seen.add(r))]
    if os.environ.get("DBG"): print("order", todo.index("U7") if "U7" in todo else None, todo.index("L1"), owner.get("L1"), [k for k in kids if "L1" in kids[k]])
    failed = []
    for ref in todo:
        if owner.get(ref) in placed:
            mates = [owner[ref]]
        else:
            mates = [o for o in placed if set(n for n in parts[o][2].values() if n not in RAILS) & set(n for n in parts[ref][2].values() if n not in RAILS)]
        if not mates:
            mates = [o for o in placed if set(parts[o][2].values()) & set(parts[ref][2].values())] or list(placed)
        cx = sum(placed[o][0] for o in mates) / len(mates); cy0 = sum(placed[o][1] for o in mates) / len(mates)
        sides = ('F',) if (ref in BACK_NO or ref in THT) else ('F', 'B')
        best = None
        step = 0.5
        for ring in range(0, 220):
            r = ring * step
            n = max(1, int(2 * math.pi * r / step))
            for k in range(n):
                t = 2 * math.pi * k / n
                x, y = round(cx + r * math.cos(t), 2), round(cy0 + r * math.sin(t), 2)
                for a in (0, 90):
                    for side in sides:
                        b = box(fps[ref][0], x, y, a)
                        if side == 'B':
                            b = (2 * x - b[2], b[1], 2 * x - b[0], b[3])
                        if not inside(b):
                            continue
                        chk = ('F', 'B') if ref in THT else (side,)
                        if any(overlap(b, bb) for s in chk for bb in boxes[s].values()):
                            continue
                        if ref.startswith('U') and any(overlap(b, bb, 0) for k, bb in boxes[other[side]].items() if k in FINE or (ref in FINE and k.startswith('U') and '#' not in k)):
                            continue
                        c = cost(ref, x, y, a, side) + 0.3 * r
                        if owner.get(ref) in placed:       # stay by the owner's pins on the shared nets (rails too)
                            o = owner[ref]; sh = set(parts[ref][2].values()) - {'GND'}
                            op = [pin_world(o, p2) for p2, n2 in parts[o][2].items() if n2 in sh] or [placed[o][:2]]
                            c += 2.0 * min(math.dist((x, y), q) for q in op)
                        if best is None or c < best[0]:
                            best = (c, x, y, a, side)
            if best is not None and r > 4 + min(best[0], 40) * 0.3:
                break
        if best is None:
            failed.append(ref)
            continue
        put(ref, best[1], best[2], best[3], best[4])
        if ref in FAN:
            b = boxes[best[4]][ref]; m = FAN[ref]
            boxes[best[4]][ref + '#fan'] = (b[0] - m, b[1] - m, b[2] + m, b[3] + m)
    far = sorted(((math.dist(placed[r][:2], placed[o][:2]), r, o) for r, o in owner.items() if r in placed and o in placed), reverse=True)
    print('farthest from owner:', ' '.join('%s>%s %.1f' % (r, o, d) for d, r, o in far[:40] if d > 6))
    nb = sum(1 for v in placed.values() if v[3] == 'B')
    fill = {s: sum((b[2] - b[0]) * (b[3] - b[1]) for b in boxes[s].values()) / (W * H) for s in 'FB'}
    print('%gx%g: placed %d/%d (%d on back), fill top %.0f%% back %.0f%%; unplaced: %s'
          % (W, H, len(placed), len(parts), nb, 100 * fill['F'], 100 * fill['B'], ' '.join(failed) or 'none'))
    json.dump({'W': W, 'H': H, 'placed': placed, 'failed': failed}, open(os.path.join(HERE, 'place_%g.json' % W), 'w'))
    if '--write' in sys.argv:
        lines = [BEGIN, ';; board %g x %g mm, 8 layers (Cam 2026-12-18): F sig / In1 GND / In2 sig / In3 VBUS48 plane / In4 +3V3 / In5 sig / In6 sig / B sig+GND, 1 oz' % (W, H),
                 '[EcadBoard 0.0 0.0 %.1f %.1f 2.0 1.6 8.0]' % (W, H),
                 '[EcadRules 0.15 0.15 0.45 0.25 0.3 0.15]',
                 # power net classes (1 oz outer): 48 V nets ride pours, traces 0.8 mm / 0.2 mm clearance (0.5 mm-pitch 48 V IC pins are 0.2 apart) where routed
                 '[EcadClass "HV" 0.8 0.2 0.8 0.4]', '[EcadClass "P5A" 1.0 0.2 0.8 0.4]',
                 '[EcadClass "P1A" 0.4 0.15 0.6 0.3]'] + \
                ['[EcadInClass "%s" "%s"]' % (n, c) for c, ns in (('HV', ('VIN_RAW', 'VIN_F', 'VIN', 'VIN_S', 'VBUS48') + tuple('P%d_%s' % (k, t) for k in range(1, 6) for t in ('OUT', 'SRC', 'SH'))),
                    ('P1A', ('+5V', 'USB_VBUS'))) for n in ns] + [
                 '[EcadPour "GND" "In1.Cu"]', '[EcadPour "GND" "B.Cu"]'] + POURS
        for ref in sorted(placed, key=lambda r: (re.sub(r'\d', '', r), int(re.sub(r'\D', '', r) or 0))):
            x, y, a, side = placed[ref]
            lines.append('[%s "%s" %.2f %.2f %.1f]' % ('EcadPlaceBack' if side == 'B' else 'EcadPlace', ref, x, y, float(a)))
        lines.append(END)
        p = os.path.join(V03, 'nerv.loon'); src = open(p).read()
        block = '\n'.join(lines) + '\n'
        src = src[:src.index(BEGIN)] + block + src[src.index(END) + len(END) + 1:] if BEGIN in src else src.rstrip('\n') + '\n\n' + block
        open(p, 'w').write(src)

if __name__ == '__main__':
    main()
