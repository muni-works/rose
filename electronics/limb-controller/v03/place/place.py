"""nerv v0.3 placement feasibility: anchors by hand, the rest packed (greedy, both sides).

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
W = float(sys.argv[1]) if len(sys.argv) > 1 else 110.0
H = float(sys.argv[2]) if len(sys.argv) > 2 and not sys.argv[2].startswith('-') else 46.0
MARGIN, GAP = 0.6, 0.25
BEGIN, END = ';; ---- placement (place/place.py)', ';; ---- end placement'
THT = {'J1', 'J3', 'J5', 'C7', 'J19', 'H1', 'H2', 'H3', 'H4', 'J4', 'J12', 'J18'}   # holes or pegs through the board
# parts that may go on the back: passives, small ICs, the DNP PD block, the hat header
BACK_NO = {'U10', 'SH1', 'Q1', 'Q7', 'Q2', 'Q3', 'RS1', 'D4', 'U1', 'L1', 'U7'}       # heat / shield stay on top
RAILS = {'GND', '+3V3', '+5V', 'VDDA', 'PHY_VDDA', 'PHY_VDDCR', 'ETH_CT', 'GND_ISO', 'VIN', 'VBUS'}

def anchors(W, H):
    """ref: ('L'|'R'|'T'|'B', along, side) for edge connectors, or (x, y, rot, side)."""
    M = 78.0                           # MCU / shield centre (fixed: the 115 mm board's extra 5 mm opens the right-hand corner)
    return {
        'J1': ('L', 11.0, 'F'),          # XT60 main in
        'J3': ('L', H - 11.0, 'F'),      # XT60 brake resistor
        'Q1': (28.0, 7.0, 0, 'F'), 'Q7': (28.0, 18.5, 0, 'F'),      # main FETs beside J1
        'Q2': (28.0, H - 7.0, 0, 'F'),                               # brake FET beside J3
        'C7': (44.0, H - 9.0, 0, 'F'),                               # 220 uF
        'J5': ('T', 46.0, 'F'),          # XT30 bus A
        'U10': (M, 23.0, 0, 'F'),
        'J12': ('B', M, 'F'),            # isolated USB-C under the MCU USB pins
        'J20': (W - 9.0, 21.0, 90, 'B'),  # hat header, back side, clear of U10 (was dead under it)
        'U15': (104.2, 38.5, 0, 'B'),   # Ethernet PHY, clear of U10's bottom pin row and out from under U27 (F)
        'J18': ('B', 61.0, 'B'),         # PD USB-C (DNP), back side
        'U21': (70.5, 37.5, 0, 'F'), 'U22': (62.5, 31.0, 0, 'B'),   # PD block together by J18 (was 30 mm apart)
        'U7': (63.74, 12.7, 90, 'F'), 'U27': (95.3, 32.5, 0, 'F'), 'T1': (75.0, 6.0, 0, 'B'),    # 5 V buck in the logic-power corner, room round it for L1/C10    # USB isolator beside J12 (was 17 mm away)
        'J2': ('T', W - 14.0, 'F'), 'J19': ('B', M + 14.0, 'F'), 'J21': ('R', 34.0, 'F'),
        'J8': ('T', 57.5, 'F'), 'J9': ('T', 66.0, 'F'), 'J10': ('T', 75.0, 'F'), 'J15': ('T', 85.0, 'F'),
        'J13': ('R', 23.0, 'F'),
        # power path held where the pours below expect it (pours drawn for these exact pads)
        'RS1': (30.58, 26.36, 0, 'F'), 'R82': (30.9, 30.48, 0, 'F'), 'R80': (27.52, 25.6, 0, 'B'), 'R81': (27.31, 29.72, 0, 'B'),
        'Q3': (42.53, 22.24, 0, 'F'), 'D4': (23.1, 29.31, 0, 'F'), 'D1': (35.05, 21.47, 90, 'B'), 'D12': (50.82, 23.43, 90, 'B'),
        'U20': (34.05, 14.53, 0, 'B'), 'Q4': (30.35, 6.16, 0, 'B'),
        'H1': (4.2, 23.0, 0, 'F'), 'H2': (W - 4.2, 4.2, 0, 'F'), 'H3': (W - 4.2, H - 4.2, 0, 'F'), 'H4': (58.0, 23.0, 0, 'F'),
    }

# 48 V copper (S3), drawn by hand for the anchored power path (x0 y0 x1 y1, higher priority fills first).
# F: VBUS sources strip, VIN_S tab strip, VIN, BRK_R. B: VIN_IN (J1 THT pin, D1, U20, R80/R81). In2: VBUS
# over the whole power zone (J3/J5/C7 THT pins tie it to F). place/stitch.py adds the via fields.
POURS = [
    '[EcadPourRect "VIN_S" "F.Cu" 29.8 0.8 36.6 28.6 6]',
    '[EcadPourRect "VBUS" "F.Cu" 19.6 0.8 25.6 24.2 5]',
    '[EcadPourRect "VIN" "F.Cu" 25.6 24.4 48.6 33.6 4]',
    '[EcadPourRect "BRK_R" "F.Cu" 13.0 24.6 37.0 45.4 3]',
    '[EcadPourRect "VIN" "B.Cu" 29.0 23.6 32.6 32.4 6]',
    '[EcadPourRect "VIN_IN" "B.Cu" 12.0 9.0 40.0 32.4 5]',
    '[EcadPourRect "VBUS" "In4.Cu" 13.0 0.8 52.0 45.4 2]',          # In4: 48 V plane in the power zone
    '[EcadPourRect "+3V3" "In4.Cu" 52.5 0.8 114.2 45.4 1]',         # In4: 3V3 plane over the logic half (hand pass 131eb92)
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

def edge_place(cy, pads, edge, along):
    pc = (sum(p[0] for p in pads.values()) / len(pads), sum(p[1] for p in pads.values()) / len(pads))
    cc = ((cy[0] + cy[2]) / 2, (cy[1] + cy[3]) / 2)
    out = {'L': (-1, 0), 'R': (1, 0), 'T': (0, -1), 'B': (0, 1)}[edge]
    a = max((0, 90, 180, 270), key=lambda a: sum(d * o for d, o in zip(rot((cc[0] - pc[0], cc[1] - pc[1]), a), out)))
    b = box(cy, 0, 0, a)
    if edge == 'L': x, y = MARGIN - b[0], along - (b[1] + b[3]) / 2
    elif edge == 'R': x, y = W - MARGIN - b[2], along - (b[1] + b[3]) / 2
    elif edge == 'T': x, y = along - (b[0] + b[2]) / 2, MARGIN - b[1]
    else: x, y = along - (b[0] + b[2]) / 2, H - MARGIN - b[3]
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
            x, y, a = edge_place(*fps[ref], sp[0], sp[1]); side = sp[2]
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
    FAN = {'U22': 0.8, 'U15': 0.4}
    for r, m in FAN.items():
        if r in placed:
            s0 = placed[r][3]; b = boxes[s0][r]
            boxes[s0][r + '#fan'] = (b[0] - m, b[1] - m, b[2] + m, b[3] + m)
    other = {'F': 'B', 'B': 'F'}
    FINE = {'U10', 'U15', 'U22', 'U27', 'U18', 'U21'}     # fine-pitch: no IC stacked on the other side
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
        lines = [BEGIN, ';; board %g x %g mm, 8 layers (2026-12-17): F sig+48 V / In1 GND / In2 sig / In3 sig / In4 48 V+3V3+GND / In5 sig / In6 sig / B sig+GND, 1 oz all (CircuitHub std)' % (W, H),
                 '[EcadBoard 0.0 0.0 %.1f %.1f 2.0 1.6 8.0]' % (W, H),
                 '[EcadRules 0.15 0.15 0.45 0.25 0.3 0.15]',
                 # power net classes (1 oz outer): 48 V nets ride pours, traces 0.8 mm / 0.2 mm clearance (0.5 mm-pitch 48 V IC pins are 0.2 apart) where routed
                 '[EcadClass "HV" 0.8 0.2 0.8 0.4]', '[EcadClass "P5A" 1.0 0.2 0.8 0.4]',
                 '[EcadClass "P1A" 0.4 0.15 0.6 0.3]'] + \
                ['[EcadInClass "%s" "%s"]' % (n, c) for c, ns in (('HV', ('VIN_IN', 'VIN', 'VIN_S', 'VBUS', 'BRK_R')),
                    ('P5A', ('PD_VBUS', 'VSERVO')), ('P1A', ('VHAT', '+5V', 'USB_VBUS'))) for n in ns] + [
                 '[EcadPour "GND" "In1.Cu"]', '[EcadPour "GND" "In4.Cu"]', '[EcadPour "GND" "B.Cu"]'] + POURS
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
