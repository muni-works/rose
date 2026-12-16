"""Generate the brick study models (cad/pack-*.loon) from one parametric layout. Run from battery/: python3 cad/gen.py
STUDY MODELS, renders only. Cells Molicel P50B 21700 (21.0 x 70.0); holder pitch 22.0. Frame: x = insertion axis
(connector at +x), y across, z up. mm. Wall 2.5 PC/ABS. Envelopes are what sizing/design.py use.
"""
import os
HERE = os.path.dirname(os.path.abspath(__file__))
P, W, D, H = 22.0, 2.5, 21.0, 70.0
MAT = '''[material "shell" 0.071 0.071 0.075 0.0 0.55]
[material "accent" 1.0 0.831 0.0 0.0 0.35]
[material "cell" 0.13 0.22 0.42 0.1 0.5]
[material "holder" 0.82 0.82 0.80 0.0 0.6]
[material "pcb" 0.05 0.32 0.18 0.1 0.45]
[material "nickel" 0.72 0.72 0.70 0.9 0.3]
[material "copper" 0.85 0.5 0.3 0.9 0.3]
[material "contact" 1.0 0.78 0.34 1.0 0.25]
[material "rubber" 0.03 0.03 0.03 0.0 0.8]
[material "fuse" 0.9 0.2 0.1 0.0 0.5]
[material "led" 0.22 1.0 0.08 0.0 0.2]
[material "vent" 0.95 0.95 0.95 0.0 0.9]
'''

def bx(a, b):
    return f'[translate {a[0]:.1f} {a[1]:.1f} {a[2]:.1f} [cube {b[0]-a[0]:.1f} {b[1]-a[1]:.1f} {b[2]-a[2]:.1f}]]'

def cyl(c, axis):
    x, y, z = c
    if axis == 'z':
        return f'[translate {x:.1f} {y:.1f} {z:.1f} [cylinder {D/2} {H}]]'
    return f'[translate {x:.1f} {y:.1f} {z:.1f} [rotate -90.0 0.0 0.0 [cylinder {D/2} {H}]]]'   # along +y

def U(xs):
    xs = list(xs)
    s = xs[0]
    for t in xs[1:]:
        s = f'[union {s} {t}]'
    return s

def layout(name):
    """returns (outer box (L, Wd, Ht), dict of part -> (geometry, material))"""
    parts = {}
    if name in ('mini',):                     # 2S1P lying side by side along y, protection BMS + gauge at -x end
        nx, nz, axis = 2, 1, 'y'
        cells_lo = (W + 14.0, W + 1.5, W + 1.5)
        L, Wd, Ht = cells_lo[0] + nx * P + 1.5 + 8.0 + W, W + 1.5 + H + 1.5 + W, 2 * W + 3.0 + D
        bms = (bx((W + 1, W + 2, W + 2), (W + 3, Wd - W - 2, Ht - W - 2)), 'pcb')     # 2S protect + BQ34Z100 board on the end
    elif name == 'pro':                       # 12S1P: 6 x 2 tiers lying along y; BMS slab on top; fuse + connector at +x
        nx, nz, axis = 6, 2, 'y'
        cells_lo = (W + 1.5, W + 1.5, W + 1.5)
        L = cells_lo[0] + nx * P + 1.5 + 20.0 + W
        Wd = W + 1.5 + H + 1.5 + W
        Ht = W + 1.5 + nz * P + 1.5 + 14.0 + W
        bms = (bx((W + 4, W + 6, Ht - W - 13), (W + 4 + 110, W + 6 + 66, Ht - W - 2)), 'pcb')   # Daly-class board, 110 x 66 [est]
    else:                                      # max 12S2P: 4 (x) x 3 (y) x 2 tiers upright, rose mini bay layout
        nx, ny, nz, axis = 4, 6, 2, 'z'
        cells_lo = (W + 1.5, W + 1.5, W + 2.0)
        L = cells_lo[0] + nx * P + 1.5 + 16.0 + 12.0 + W
        Wd = W + 1.5 + 3 * P + 1.5 + W
        Ht = W + 2.0 + 2 * H + 4.0 + 2.0 + W
        x0 = cells_lo[0] + nx * P + 2.0
        bms = (bx((x0, W + 2, W + 20), (x0 + 12, Wd - W - 2, W + 20 + 110)), 'pcb')         # board upright on the dock face
    cells = []
    if axis == 'y':
        for i in range(nx):
            for k in range(nz):
                cells.append(cyl((cells_lo[0] + P / 2 + i * P, cells_lo[1], cells_lo[2] + P / 2 + k * P), 'y'))
        hold_a = bx((cells_lo[0] - 1, cells_lo[1] - 1.5, cells_lo[2] - 1), (cells_lo[0] + nx * P + 1, cells_lo[1] + 6, cells_lo[2] + nz * P + 1))
        hold_b = bx((cells_lo[0] - 1, cells_lo[1] + H - 6, cells_lo[2] - 1), (cells_lo[0] + nx * P + 1, cells_lo[1] + H + 1.5, cells_lo[2] + nz * P + 1))
        strips = U([bx((cells_lo[0] + i * P + 2, cells_lo[1] - 2.3, cells_lo[2] + 2), (cells_lo[0] + i * P + P - 2, cells_lo[1] - 1.6, cells_lo[2] + nz * P - 2)) for i in range(nx)]
                   + [bx((cells_lo[0] + i * P + 2, cells_lo[1] + H + 1.6, cells_lo[2] + 2), (cells_lo[0] + i * P + P - 2, cells_lo[1] + H + 2.3, cells_lo[2] + nz * P - 2)) for i in range(nx)])
        top_cells = cells_lo[2] + nz * P
    else:
        for i in range(nx):
            for j in range(3):
                for k in range(nz):
                    cells.append(cyl((cells_lo[0] + P / 2 + i * P, cells_lo[1] + P / 2 + j * P, cells_lo[2] + k * (H + 4)), 'z'))
        hold_a = U([bx((cells_lo[0] - 1, cells_lo[1] - 1, cells_lo[2] + k * (H + 4) - 1), (cells_lo[0] + nx * P + 1, cells_lo[1] + 3 * P + 1, cells_lo[2] + k * (H + 4) + 6)) for k in range(nz)])
        hold_b = U([bx((cells_lo[0] - 1, cells_lo[1] - 1, cells_lo[2] + k * (H + 4) + H - 6), (cells_lo[0] + nx * P + 1, cells_lo[1] + 3 * P + 1, cells_lo[2] + k * (H + 4) + H + 1)) for k in range(nz)])
        strips = U([bx((cells_lo[0] + i * P + 2, cells_lo[1] + 2, cells_lo[2] + k * (H + 4) + z), (cells_lo[0] + i * P + P - 2, cells_lo[1] + 3 * P - 2, cells_lo[2] + k * (H + 4) + z + 0.7))
                    for i in range(nx) for k in range(nz) for z in (-1.5, H + 0.8)])
        top_cells = cells_lo[2] + 2 * H + 4
    parts['cells'] = (U(cells), 'cell')
    parts['holders'] = (U([hold_a, hold_b]), 'holder')
    parts['links'] = (strips, 'copper' if name != 'mini' else 'nickel')
    parts['bms'] = bms
    # connector at +x: power blades + signal pins, sealed boss
    cz0, cz1 = Ht * 0.3, Ht * 0.7 if name != 'max' else Ht * 0.45
    if name == 'max':
        cz0, cz1 = Ht * 0.2, Ht * 0.4
    parts['conn'] = (bx((L - W - 10, Wd * 0.2, cz0), (L + 3, Wd * 0.8, cz1)), 'rubber')
    cw = (Wd * 0.6) / 5
    parts['blades'] = (U([bx((L + 3, Wd * 0.2 + cw * 0.6, cz0 + 3), (L + 4, Wd * 0.2 + cw * 1.4, cz1 - 3)),
                          bx((L + 3, Wd * 0.8 - cw * 1.4, cz0 + 3), (L + 4, Wd * 0.8 - cw * 0.6, cz1 - 3))]
                         + [f'[translate {L+3:.1f} {Wd*0.5 + o:.1f} {(cz0+cz1)/2:.1f} [rotate 0.0 90.0 0.0 [cylinder 1.0 1.0]]]' for o in (-4.0, 0.0, 4.0)]), 'contact')
    if name != 'mini':
        parts['fuse'] = (bx((L - W - 18, Wd * 0.3, Ht * 0.72 if name == 'pro' else Ht * 0.5), (L - W - 11, Wd * 0.7, (Ht * 0.72 if name == 'pro' else Ht * 0.5) + 10)), 'fuse')
    # case: 2.5 wall shell (drawn as a hollow box), top with grip + latch button, side gauge, vent membrane
    outer, inner = bx((0, 0, 0), (L, Wd, Ht)), bx((W, W, W), (L - W, Wd - W, Ht - W))
    zs = Ht - 14.0                                                    # case split: base + lid, gasket at zs
    base = f'[difference {bx((W, W, W), (L - W, Wd - W, zs + 0.01))} {bx((0, 0, 0), (L, Wd, zs))}]'
    lid = f'[difference {bx((W, W, zs - 0.01), (L - W, Wd - W, Ht - W))} {bx((0, 0, zs), (L, Wd, Ht))}]'
    parts['case'] = (base, 'shell')
    parts['lid'] = (lid, 'shell')
    parts['gasket'] = (f'[difference {bx((W + 1.0, W + 1.0, zs - 1), (L - W - 1.0, Wd - W - 1.0, zs + 1))} {bx((W - 0.4, W - 0.4, zs - 0.8), (L - W + 0.4, Wd - W + 0.4, zs + 0.8))}]', 'rubber')
    parts['rails'] = (U([bx((6, Wd * 0.15, -3), (L - 14, Wd * 0.15 + 6, 0)), bx((6, Wd * 0.85 - 6, -3), (L - 14, Wd * 0.85, 0))]), 'shell')
    parts['pawl'] = (bx((8, Wd * 0.4, -2.5), (16, Wd * 0.6, 0)), 'accent')     # pawl keeper notch in the base (the pawl is in the bay)
    parts['relief'] = (bx((L * 0.3, Wd - 0.4, Ht * 0.25), (L * 0.6, Wd + 0.2, zs - 6)), 'vent')   # thinned 1.0 mm relief panel, +y wall
    parts['grip'] = (bx((L * 0.2, Wd * 0.3, Ht), (L * 0.7, Wd * 0.7, Ht + 3)), 'accent')
    parts['latch'] = (bx((3, Wd * 0.35, Ht), (13, Wd * 0.65, Ht + 2.5)), 'accent')
    parts['gauge'] = (U([bx((8 + i * 6, -0.6, Ht - 9), (12 + i * 6, 0, Ht - 6)) for i in range(5)]), 'led')
    parts['vent'] = (f'[translate {L*0.85:.1f} -0.5 {Ht*0.5:.1f} [rotate -90.0 0.0 0.0 [cylinder 5.0 0.6]]]', 'vent')
    return (L, Wd, Ht), parts

def write(name, keep, tag):
    (L, Wd, Ht), parts = layout(name)
    ps = [p for p in parts if p in keep]
    s = MAT + f'; {name} brick, {tag}: {L:.0f} x {Wd:.0f} x {Ht:.0f} mm outer. STUDY MODEL (render only).\n'
    s += ''.join(f'[let g-{p} {parts[p][0]}]\n' for p in ps)
    s += '[assembly #[' + ' '.join(f'[part "{p}" g-{p} "{parts[p][1]}"]' for p in ps) + ']\n #['
    s += ' '.join(f'[instance "{p}_i" "{p}" 0.0 0.0 0.0]' for p in ps) + ']\n #['
    s += ' '.join(f'[fixed-joint "f-{p}" "{ps[0]}_i" 0.0 0.0 0.0 "{p}_i" 0.0 0.0 0.0]' for p in ps[1:]) + f'] "{ps[0]}_i"]\n'
    open(os.path.join(HERE, f'pack-{name}-{tag}.loon'), 'w').write(s)
    return L, Wd, Ht

if __name__ == '__main__':
    inside = ['cells', 'holders', 'links', 'bms', 'conn', 'blades', 'fuse']
    for n in ('mini', 'pro', 'max'):
        dims = write(n, ['case', 'lid', 'grip', 'latch', 'gauge', 'vent', 'conn', 'blades', 'rails', 'pawl', 'relief'], 'closed')
        write(n, ['case', 'gasket', 'cells', 'holders', 'links', 'bms', 'conn', 'blades', 'fuse', 'rails', 'relief'], 'open')
        print(n, 'outer %.0f x %.0f x %.0f mm' % dims)
