"""kore v0 placement: anchors by hand, the rest packed next to what it connects to (brain's place.py).

    python3 place.py        (rewrites the placement block at the end of kore.loon)

Card 69.6 x 45, fingers along the bottom edge (y = 45), pin 1 on the left seen from the top.
The M2.5 holes sit mid-board (nogn's standoffs), so both DRAMs go above the SoC:
CH1 leaves the SoC's top edge -> DRAM1 straight above; CH0 leaves its left edge, but the left
hole blocks that side -> DRAM0 in the top-left corner. PCIe, eMMC, GMAC, CSI and the PMIC
control leave the right edge -> PMIC, RK860s and PHY to the right; HDMI and USB leave the
bottom edge -> straight down to the fingers. eMMC, PHY and small parts on the back (STACKUP.md).
BGA decoupling (gen_kore's SoC power map + LPDDR5 caps) on the back under the balls of its rail:
0201 / 0402 spread over the rail's ball cluster, bulk at the field edge (decap_plan).
"""
import math, os, re, sys

HERE = os.path.dirname(os.path.abspath(__file__))
LOON = os.path.join(HERE, 'kore.loon')
KI = '/Applications/KiCad/KiCad.app/Contents/SharedSupport/footprints'
LIBS = {'kore': os.path.join(HERE, 'kore.pretty')}
W, H = 69.6, 45.0
MARGIN, GAP = 0.6, 0.2
BEGIN, END = ';; ---- placement (place.py)', ';; ---- end placement'
STACK = ['F.Cu', 'In1.Cu GND', 'In2.Cu DQ', 'In3.Cu SoC power', 'In4.Cu GND', 'In5.Cu CA/PCIe', 'In6.Cu DDR/IO power',
         'In7.Cu GND', 'In8.Cu sig', 'B.Cu']
EDGE_X = 34.8 - 0.625          # fingers centred on the card [G]
# Jetson module drawing DS-11105-001 v1.5 fig. 5-1/5-2 [S]: drawing datum (x, y) -> kore (x + 2.0, 39.0 - y)
J = lambda x, y: (round(x + 2.0, 2), round(39.0 - y, 2))
GPU = J(32.80, 18.81)                                     # SoC centroid: the module's thermal plate sits here
PLATE_HOLES = [J(12.15, 33.21), J(53.45, 33.21), J(12.15, 4.41), J(53.45, 4.41)]    # 4x 3.2, plate
ANCHORS = {   # ref: (x, y, rot, side)
    'U_SOC': (GPU[0], GPU[1], 0, 'F'),
    'U_DRAM0': (16.4, GPU[1], 180, 'F'),  # left of the SoC, CH0 edge; 180 so D0A/D0B face their SoC rows (crossings 2080 -> 472) [kore]
    'U_DRAM1': (52.0, GPU[1], 180, 'F'),  # right: CH1 leaves the top edge and turns right [the holes leave no room above]; 180 (crossings 1824 -> 529) [kore]
    'U_PMIC': (GPU[0], 4.5, 0, 'F'),      # top band between the plate holes
    'J_EDGE': (EDGE_X, 43.75, 0, 'F'),
    'H1': J(1.00, 37.66) + (0, 'F'), 'H2': J(64.60, 38.05) + (0, 'F'),       # 2x 2.75, carrier standoffs
    'H3': PLATE_HOLES[0] + (0, 'F'), 'H4': PLATE_HOLES[1] + (0, 'F'),
    'H5': PLATE_HOLES[2] + (0, 'F'), 'H6': PLATE_HOLES[3] + (0, 'F'),
}
if os.environ.get('PLACE_OVERRIDE'):
    import json
    ANCHORS.update({k: tuple(v) for k, v in json.loads(os.environ['PLACE_OVERRIDE']).items()})
THT = re.compile(r'^(H\d|J_EDGE|U_PMIC)')     # blocks both sides
SOC_RAILS = re.compile(r'^(VDD_|VCC|VDDA|VDDQ|VDD2|AVDD|VCCA|VCCIO|PMIC_VCCIO|EMMC_VDDI)')
PLANE = {'GND'}
KEEPOUTS = [(0, 40.5, W, H)]      # finger band, both sides
# back: the module's thermal bracket (fig. 5-2): 4x 7.7 circles at the plate holes, a 6 mm bar
# (drawing y 15.81..21.81, x 16.53..49.07) and 5 mm arms from each hole to the bar ends
BACK_KEEPOUTS = [(x - 3.85, y - 3.85, x + 3.85, y + 3.85) for x, y in PLATE_HOLES]
BACK_KEEPOUTS.append((J(16.53, 0)[0], J(0, 21.81)[1], J(49.07, 0)[0], J(0, 15.81)[1]))
for hx, hy in PLATE_HOLES:
    ex, ey = (J(19.0, 18.81) if hx < GPU[0] else J(46.6, 18.81))
    for k in range(11):
        px, py = hx + (ex - hx) * k / 10, hy + (ey - hy) * k / 10
        BACK_KEEPOUTS.append((px - 2.5, py - 2.5, px + 2.5, py + 2.5))
BACK = re.compile(r'^(U_EMMC|U_PHY|U[1-4]$|U_RTC|U8|U9|U10|Y)')   # small ICs on the back (STACKUP.md area budget)


def parse_loon():
    src = open(LOON).read()
    parts = {}
    for ref, lib, val, fp, pins in re.findall(r'\[part "([^"]+)" "([^"]+)" "([^"]*)" "([^"]*)"\n  #\[([^\]]*)\]\]', src):
        toks = re.findall(r'"([^"]*)"', pins)
        if fp:
            parts[ref] = (fp, dict(zip(toks[::2], toks[1::2])))
    return src, parts


def fp_file(fp):
    lib, name = fp.split(':')
    d = LIBS.get(lib, os.path.join(KI, lib + '.pretty'))
    return os.path.join(d, name + '.kicad_mod')


_cache = {}


def footprint(fp):
    """(courtyard box (x0,y0,x1,y1) at rot 0, {pad: (x, y)})"""
    if fp in _cache:
        return _cache[fp]
    t = open(fp_file(fp)).read()
    pads = {}
    for num, x, y in re.findall(r'\(pad "([^"]*)" \w+ \w+\s*\(at ([\-\d\.]+) ([\-\d\.]+)', t):
        pads.setdefault(num, (float(x), float(y)))
    xs, ys = [], []
    for blk in re.split(r'\((?=fp_|pad )', t):
        if blk.startswith('fp_circle') and '"F.CrtYd"' in blk:
            (cx, cy), = re.findall(r'center ([\-\d\.]+) ([\-\d\.]+)', blk)
            (ex, ey), = re.findall(r'end ([\-\d\.]+) ([\-\d\.]+)', blk)
            rr = math.hypot(float(ex) - float(cx), float(ey) - float(cy))
            xs += [float(cx) - rr, float(cx) + rr]
            ys += [float(cy) - rr, float(cy) + rr]
    for blk in re.findall(r'\((?:fp_line|fp_rect|fp_poly)\b.*?\(layer "F\.CrtYd"\)', t, re.S):
        for x, y in re.findall(r'\((?:start|end|xy|center) ([\-\d\.]+) ([\-\d\.]+)\)', blk):
            xs.append(float(x))
            ys.append(float(y))
    if not xs:
        xs = [p[0] for p in pads.values()] or [0]
        ys = [p[1] for p in pads.values()] or [0]
        xs += [min(xs) - 0.5, max(xs) + 0.5]
        ys += [min(ys) - 0.5, max(ys) + 0.5]
    _cache[fp] = ((min(xs), min(ys), max(xs), max(ys)), pads)
    return _cache[fp]


def rot(p, a):
    a = math.radians(a)
    c, s = math.cos(a), math.sin(a)
    return (p[0] * c - p[1] * s, p[0] * s + p[1] * c)


def world(fp, x, y, a, side, local):
    lx, ly = local
    if side == 'B':
        ly = -ly
    q = rot((lx, ly), a)
    return (x + q[0], y + q[1])


def box(fp, x, y, a, side):
    b = footprint(fp)[0]
    pts = [world(fp, x, y, a, side, c) for c in ((b[0], b[1]), (b[2], b[1]), (b[2], b[3]), (b[0], b[3]))]
    return (min(p[0] for p in pts), min(p[1] for p in pts), max(p[0] for p in pts), max(p[1] for p in pts))


def overlap(a, b, g=GAP):
    return not (a[2] + g <= b[0] or b[2] + g <= a[0] or a[3] + g <= b[1] or b[3] + g <= a[1])


def inside(b):
    return b[0] >= MARGIN and b[1] >= MARGIN and b[2] <= W - MARGIN and b[3] <= H - MARGIN


DECAP_BGAS = ('U_SOC', 'U_DRAM0', 'U_DRAM1')
DECAP_SECTIONS = ((';; ---- RK3588 power map', ';; clock, reset'), (';; ---- LPDDR5', BEGIN))
DECAP_SIZE = lambda fp: 0 if 'C_0201' in fp else 1 if 'C_0402' in fp else 2      # small first: the area under a field is scarce


def decap_plan(parts, placed):
    """{cap ref: (x, y) target} for every 2-pin cap from a BGA rail to GND.
    Caps of a rail are shared among the BGAs by their ball counts on it; the
    0201 / 0402 ones spread over the rail's ball cluster (one per stretch of
    balls), the bulk (0603 and up) sit just outside the field edge nearest
    that cluster."""
    balls = {}      # rail -> {bga: [(x, y)]}
    for b in DECAP_BGAS:
        if b not in placed:
            continue
        fp, pins = parts[b]
        pads = footprint(fp)[1]
        for pin, net in pins.items():
            if pin in pads and net != 'GND' and (SOC_RAILS.match(net) or net.startswith('VDD')):
                balls.setdefault(net, {}).setdefault(b, []).append(world(fp, *placed[b], pads[pin]))
    # only the BGA decoupling of gen_kore's SoC power map and LPDDR5 sections:
    # regulator input / output caps elsewhere stay with their converter
    src = open(LOON).read()
    own = set()
    for a_, b_ in DECAP_SECTIONS:
        i_ = src.index(a_)
        j_ = src.find(b_, i_)
        own |= set(re.findall(r'\[part "(C\d+)"', src[i_:j_ if j_ >= 0 else len(src)]))  # fresh loon: no placement yet
    caps = {}
    for ref, (fp, pins) in parts.items():
        nets = list(pins.values())
        if ref in own and len(nets) == 2 and 'GND' in nets:
            rail = next(n for n in nets if n != 'GND') if nets.count('GND') == 1 else None
            if rail in balls:
                caps.setdefault(rail, []).append(ref)
    plan = {}
    for rail, refs in caps.items():
        by = balls[rail]
        total = sum(len(v) for v in by.values())
        small = sorted(r for r in refs if re.search(r'C_0(201|402)_', parts[r][0]))
        bulk = sorted(r for r in refs if r not in small)
        for group, is_bulk in ((small, False), (bulk, True)):
            # largest-remainder share per BGA
            share = {b: len(group) * len(v) / total for b, v in by.items()}
            cnt = {b: int(v) for b, v in share.items()}
            for b in sorted(share, key=lambda b: share[b] - cnt[b], reverse=True)[:len(group) - sum(cnt.values())]:
                cnt[b] += 1
            it = iter(group)
            for b, k in cnt.items():
                pts = sorted(by[b], key=lambda p: (round(p[1], 1), p[0]))
                bb = box(parts[b][0], *placed[b])
                for i in range(k):
                    if not is_bulk:
                        plan[next(it)] = pts[int((i + 0.5) * len(pts) / k)]
                        continue
                    cx = sum(p[0] for p in pts) / len(pts); cy = sum(p[1] for p in pts) / len(pts)
                    d = {'l': cx - bb[0], 'r': bb[2] - cx, 't': cy - bb[1], 'b': bb[3] - cy}
                    e = min(d, key=d.get)
                    off = (i - (k - 1) / 2) * 1.8
                    plan[next(it)] = {'l': (bb[0] - 1.0, cy + off), 'r': (bb[2] + 1.0, cy + off),
                                      't': (cx + off, bb[1] - 1.0), 'b': (cx + off, bb[3] + 1.0)}[e]
    return plan


def main():
    src, parts = parse_loon()
    placed, boxes = {}, {'F': [], 'B': []}

    def put(ref, x, y, a, side):
        fp = parts[ref][0]
        b = box(fp, x, y, a, side)
        placed[ref] = (x, y, a, side)
        for s in (('F', 'B') if THT.match(ref) else (side,)):
            boxes[s].append((b, ref))
        return b

    for ref, (x, y, a, side) in ANCHORS.items():
        if ref in parts:
            put(ref, x, y, a, side)
    # pins of anchored / placed parts, by net
    def net_points():
        pts = {}
        for ref, (x, y, a, side) in placed.items():
            fp, pins = parts[ref]
            pads = footprint(fp)[1]
            for pin, net in pins.items():
                if pin in pads:
                    pts.setdefault(net, []).append(world(fp, x, y, a, side, pads[pin]))
        return pts

    for k in KEEPOUTS:
        boxes['F'].append((k, 'keepout'))
        boxes['B'].append((k, 'keepout'))
    for k in BACK_KEEPOUTS:
        boxes['B'].append((k, 'bracket'))
    soc_box = box(parts['U_SOC'][0], *placed['U_SOC']) if 'U_SOC' in placed else (0, 0, W, H)
    dram_boxes = {r: box(parts[r][0], *placed[r]) for r in ('U_DRAM0', 'U_DRAM1') if r in placed}
    # order: ICs and inductors first, then the passives by how many signal nets tie them down
    rest = [r for r in parts if r not in placed]
    decap = decap_plan(parts, placed)
    weight = lambda r: (0 if r == 'U_EMMC' else 1 + DECAP_SIZE(parts[r][0]) if r in decap else 4 if re.match(r'^(U|Y|L|D|F|Q)', r) else 5, -len(parts[r][1]))
    rest.sort(key=weight)
    for ref in rest:
        fp, pins = parts[ref]
        pts = net_points()
        sig = [n for n in pins.values() if n not in PLANE]
        side = 'B' if BACK.match(ref) else 'F'
        target = None
        # decoupling of a rail with balls on a BGA: on the back, under that rail's balls
        if ref in decap:
            side, target = 'B', decap[ref]
        if target is None and not re.match(r'^(U|L)', ref):
            near = [r_ for r_, (_, _, _, sd) in placed.items() if sd == 'B' and r_ not in ('U_SOC',)
                    and set(parts[r_][1].values()) & (set(sig) - PLANE) and BACK.match(r_)]
            if near and not any(SOC_RAILS.match(n) for n in sig):
                side = 'B'
        if target is None:
            cand = [p for n in sig for p in pts.get(n, []) if not SOC_RAILS.match(n) or len(sig) == 1]
            if not cand:
                cand = [p for n in sig for p in pts.get(n, [])]
            target = (sum(p[0] for p in cand) / len(cand), sum(p[1] for p in cand) / len(cand)) if cand else (W / 2, H / 2)
        def spiral(side):
            best = None
            for rr in [i * 0.25 for i in range(0, 160)]:
                steps = max(1, int(2 * math.pi * rr / 0.25))
                for k in range(steps):
                    ang = 2 * math.pi * k / steps
                    x, y = round(target[0] + rr * math.cos(ang), 2), round(target[1] + rr * math.sin(ang), 2)
                    for a in (0, 90):
                        b = box(fp, x, y, a, side)
                        if not inside(b):
                            continue
                        if any(overlap(b, ob) for ob, _ in boxes[side]):
                            continue
                        if THT.match(ref) and any(overlap(b, ob) for ob, _ in boxes['B' if side == 'F' else 'F']):
                            continue
                        best = (x, y, a)
                        break
                    if best:
                        break
                if best:
                    break
            return best
        best = spiral(side)
        if not best and not re.match(r'^(U|J|H)', ref):
            side = 'B' if side == 'F' else 'F'
            best = spiral(side)
        if not best:
            fl = {s_: sum((b_[2] - b_[0]) * (b_[3] - b_[1]) for b_, _ in boxes[s_]) / (W * H) for s_ in 'FB'}; sys.exit(f'no room for {ref} {fp} side {side}; placed {len(placed)}, fill {fl}')
        put(ref, best[0], best[1], best[2], side)

    lines = [BEGIN, f';; board {W:g} x {H:g} mm, 1.2 mm, 10-layer: ' + ' / '.join(STACK),
             f'[EcadBoard 0.0 0.0 {W:.1f} {H:.1f} 1.5 1.2 10.0]',
             '[EcadRules 0.09 0.09 0.40 0.20 0.3 0.15]',
             '[EcadPour "GND" "In1.Cu"]', '[EcadPour "GND" "In4.Cu"]', '[EcadPour "GND" "In7.Cu"]']
    for ref in sorted(placed, key=lambda r: (re.sub(r'\d+$', '', r), int(re.sub(r'\D', '', r) or 0))):
        x, y, a, side = placed[ref]
        form = 'EcadPlaceBack' if side == 'B' else 'EcadPlace'
        lines.append(f'[{form} "{ref}" {x:.2f} {y:.2f} {float(a):.1f}]')
    lines.append(END)
    block = '\n'.join(lines) + '\n'
    if BEGIN in src:
        src = src[:src.index(BEGIN)] + block + src[src.index(END) + len(END) + 1:]
    else:
        src = src.rstrip('\n') + '\n\n' + block
    open(LOON, 'w').write(src)
    fill = {s: sum((b[2] - b[0]) * (b[3] - b[1]) for b, _ in boxes[s]) / (W * H) for s in 'FB'}
    print(f'placed {len(placed)} parts; courtyard fill front {100 * fill["F"]:.0f}%, back {100 * fill["B"]:.0f}%')


if __name__ == '__main__':
    main()
