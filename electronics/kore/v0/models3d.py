"""Attach 3D models to kore.kicad_pcb.

    python3 models3d.py        (after vcad export; writes 3d/*.wrl and patches kore.kicad_pcb in place)

VRML models for what KiCad has no model for (heights [E]), built in layers: a ball field
under the package, the body or substrate, the die and land-side caps on the SoC, and
dot-matrix laser markings with a pin-1 dot. Chips that do have KiCad models (PMIC, PHY)
get a marking overlay as a second model on top of KiCad's.
"""
import os, re

HERE = os.path.dirname(os.path.abspath(__file__))
PCB = os.path.join(HERE, 'kore.kicad_pcb')
D = os.path.join(HERE, '3d')
U = 2.54   # KiCad VRML unit = 0.1 in
TAG = 'kore-3d'

# 5x7 dot-matrix font, rows top to bottom
FONT = {
    'A': ['01110', '10001', '10001', '11111', '10001', '10001', '10001'],
    'B': ['11110', '10001', '10001', '11110', '10001', '10001', '11110'],
    'C': ['01110', '10001', '10000', '10000', '10000', '10001', '01110'],
    'D': ['11110', '10001', '10001', '10001', '10001', '10001', '11110'],
    'E': ['11111', '10000', '10000', '11110', '10000', '10000', '11111'],
    'F': ['11111', '10000', '10000', '11110', '10000', '10000', '10000'],
    'G': ['01110', '10001', '10000', '10111', '10001', '10001', '01111'],
    'H': ['10001', '10001', '10001', '11111', '10001', '10001', '10001'],
    'I': ['01110', '00100', '00100', '00100', '00100', '00100', '01110'],
    'K': ['10001', '10010', '10100', '11000', '10100', '10010', '10001'],
    'L': ['10000', '10000', '10000', '10000', '10000', '10000', '11111'],
    'M': ['10001', '11011', '10101', '10101', '10001', '10001', '10001'],
    'N': ['10001', '11001', '10101', '10011', '10001', '10001', '10001'],
    'O': ['01110', '10001', '10001', '10001', '10001', '10001', '01110'],
    'P': ['11110', '10001', '10001', '11110', '10000', '10000', '10000'],
    'R': ['11110', '10001', '10001', '11110', '10100', '10010', '10001'],
    'S': ['01111', '10000', '10000', '01110', '00001', '00001', '11110'],
    'T': ['11111', '00100', '00100', '00100', '00100', '00100', '00100'],
    'V': ['10001', '10001', '10001', '10001', '10001', '01010', '00100'],
    'Y': ['10001', '10001', '01010', '00100', '00100', '00100', '00100'],
    '0': ['01110', '10001', '10011', '10101', '11001', '10001', '01110'],
    '1': ['00100', '01100', '00100', '00100', '00100', '00100', '01110'],
    '2': ['01110', '10001', '00001', '00010', '00100', '01000', '11111'],
    '3': ['11110', '00001', '00001', '01110', '00001', '00001', '11110'],
    '4': ['00010', '00110', '01010', '10010', '11111', '00010', '00010'],
    '5': ['11111', '10000', '11110', '00001', '00001', '10001', '01110'],
    '6': ['00110', '01000', '10000', '11110', '10001', '10001', '01110'],
    '8': ['01110', '10001', '10001', '01110', '10001', '10001', '01110'],
    '9': ['01110', '10001', '10001', '01111', '00001', '00010', '01100'],
    '-': ['00000', '00000', '00000', '11111', '00000', '00000', '00000'],
    '.': ['00000', '00000', '00000', '00000', '00000', '01100', '01100'],
    ' ': ['00000'] * 7,
}
INK = (0.62, 0.63, 0.66)          # laser marking
BALL = (0.78, 0.78, 0.80)         # solder balls


def mat(c, spec=0.25, shine=0.3):
    return f'Appearance {{ material Material {{ diffuseColor {c[0]} {c[1]} {c[2]} specularColor {spec} {spec} {spec} shininess {shine} }} }}'


def box(cx, cy, z0, x, y, z, c, spec=0.25, shine=0.3):
    return (f'Transform {{ translation {cx / U:.4f} {cy / U:.4f} {(z0 + z / 2) / U:.4f} children [ Shape {{ appearance {mat(c, spec, shine)} '
            f'geometry Box {{ size {x / U:.4f} {y / U:.4f} {z / U:.4f} }} }} ] }}\n')


def marking(lines, z, cx=0.0, cy=0.0, dot=0.11, mirror=False):
    """dot-matrix text centred at (cx, cy) on a surface at height z; lines = [(text, scale)]"""
    out, heights = [], [7 * dot * s + 2.5 * dot * s for _, s in lines]
    y = cy + sum(heights) / 2
    for text, s in lines:
        d = dot * s
        w = len(text) * 6 * d - d
        x0 = cx - w / 2
        for i, ch in enumerate(text.upper()):
            for r, row in enumerate(FONT.get(ch, FONT[' '])):
                for k, bit in enumerate(row):
                    if bit == '1':
                        px = x0 + (i * 6 + k) * d + d / 2
                        py = y - r * d - d / 2
                        out.append(box(-px if mirror else px, -py if mirror else py, z, d * 0.86, d * 0.86, 0.01, INK, 0.1, 0.1))
        y -= 7 * d + 2.5 * d
    return ''.join(out)


def pin1(x, y, z, r=0.35):
    return box(x, y, z, r, r, 0.012, INK, 0.1, 0.1)


def balls(x, y, pitch, h, inset):
    """a visible ring of solder balls just inside the package edge (the inner field can't be seen)"""
    out, s = [], pitch * 0.55
    nx, ny = int((x - 2 * inset) / pitch) + 1, int((y - 2 * inset) / pitch) + 1
    for i in range(nx):
        for j in (0, ny - 1):
            out.append(box(-x / 2 + inset + i * pitch, -y / 2 + inset + j * pitch, 0, s, s, h, BALL, 0.6, 0.6))
    for j in range(1, ny - 1):
        for i in (0, nx - 1):
            out.append(box(-x / 2 + inset + i * pitch, -y / 2 + inset + j * pitch, 0, s, s, h, BALL, 0.6, 0.6))
    return ''.join(out)


def soc():
    """RK3588 FCBGA-1088: 0.35 balls, 1.1 substrate, bare flip-chip die, 0402 land-side caps round the die [E]"""
    g = balls(23, 23, 0.65, 0.35, 0.6)
    g += box(0, 0, 0.35, 23, 23, 1.1, (0.07, 0.16, 0.10), 0.35, 0.4)            # substrate
    g += box(0, 0, 1.45, 22.4, 22.4, 0.02, (0.10, 0.22, 0.14), 0.2, 0.2)          # solder-resist top
    g += box(0, 0, 1.47, 14.6, 13.8, 0.06, (0.22, 0.20, 0.17), 0.2, 0.2)          # underfill fillet
    g += box(0, 0, 1.47, 14.0, 13.2, 0.78, (0.09, 0.09, 0.10), 0.9, 0.9)         # die (silicon back side)
    for i in range(6):                                                         # land-side caps, two rows each side
        for sgn in (-1, 1):
            g += box(-6.6 + i * 2.64, sgn * 9.0, 1.47, 0.9, 0.5, 0.45, (0.55, 0.45, 0.30))
            g += box(sgn * 9.2, -6.6 + i * 2.64, 1.47, 0.5, 0.9, 0.45, (0.55, 0.45, 0.30))
    g += marking([('ROCKCHIP', 1.4), ('RK3588', 1.9), ('K2N64 2649', 1.0)], 2.25)
    g += pin1(-10.6, 10.6, 1.47)
    return g


def molded(x, y, h, standoff, pitch, lines, p1, col=(0.08, 0.08, 0.09), mirror=False):
    g = balls(x, y, pitch, standoff, 0.6) if standoff else ''
    g += box(0, 0, standoff, x, y, h, col, 0.15, 0.2)
    g += box(0, 0, standoff + h - 0.02, x - 0.3, y - 0.3, 0.02, (0.11, 0.11, 0.12), 0.1, 0.1)
    g += marking(lines, standoff + h + 0.005, mirror=mirror)
    g += pin1((x / 2 - p1) if mirror else (-x / 2 + p1), -(y / 2 - p1) if mirror else (y / 2 - p1), standoff + h + 0.005)
    return g


def plain(x, y, h, c):
    return box(0, 0, 0, x, y, h, c)


MODELS = {   # footprint: (file, vrml body, replace KiCad's model?)
    'kore:Rockchip_FCBGA-1088_23x23mm_P0.65mm': ('rk3588.wrl', soc(), True),
    'kore:Micron_TFBGA-315_12.4x15mm': ('lpddr5.wrl', molded(12.4, 15, 0.75, 0.25, 0.65,
                                        [('MICRON', 1.6), ('Y42M', 1.6), ('62F2G32D4DS', 1.0), ('LPDDR5 8GB', 1.0)], 1.2), True),
    'Package_BGA:LFBGA-153_11.5x13mm_Layout14x14_P0.5mm': ('emmc.wrl', molded(11.5, 13, 0.8, 0.2, 0.5,
                                        [('FORESEE', 1.5), ('EMMC 64GB', 1.3), ('FEMDNN064G', 1.0)], 1.0, mirror=True), True),   # back side: drawn rotated 180 so it reads from below
    'kore:Rockchip_WLCSP-20_1.65x2.05mm_P0.4mm': ('rk860.wrl', box(0, 0, 0.15, 1.65, 2.05, 0.35, (0.20, 0.20, 0.24), 0.9, 0.9)
                                        + balls(1.65, 2.05, 0.4, 0.15, 0.2), True),
    'kore:Texas_RPW0010A_VQFN-HR-10_2x2mm': ('tps25947.wrl', molded(2, 2, 0.75, 0, 0.5, [], 0.35), True),
    'Inductor_SMD:L_Taiyo-Yuden_MD-3030': ('md3030.wrl', box(0, 0, 0, 3, 3, 1.5, (0.30, 0.30, 0.32))
                                        + box(0, 0, 1.5, 2.6, 2.6, 0.01, (0.36, 0.36, 0.38)), True),
    'Package_DFN_QFN:DHVQFN-20-1EP_2.5x4.5mm_P0.5mm_EP1x3mm': ('lsf0108.wrl', molded(2.5, 4.5, 0.85, 0, 0.5, [], 0.35), True),
    # overlays on KiCad's own models: markings only, at the package top [E heights]
    'Package_DFN_QFN:ArtInChip_QFN-68-1EP_7x7mm_P0.35mm_EP5.49x5.49mm_ThermalVias':
        ('rk806_mark.wrl', marking([('ROCKCHIP', 1.0), ('RK806-1', 1.3)], 0.905) + pin1(-2.8, 2.8, 0.905, 0.4), False),
    'Package_DFN_QFN:QFN-40-1EP_5x5mm_P0.4mm_EP3.6x3.6mm':
        ('rtl8211f_mark.wrl', marking([('REALTEK', 0.8), ('8211F', 1.0)], 0.905, mirror=True) + pin1(1.9, -1.9, 0.905, 0.3), False),
}


def main():
    os.makedirs(D, exist_ok=True)
    for f in os.listdir(D):
        if f.endswith('.wrl'):
            os.remove(os.path.join(D, f))
    for fp, (name, body, _) in MODELS.items():
        open(os.path.join(D, name), 'w').write('#VRML V2.0 utf8\n' + body)
    t = open(PCB).read()
    parts = re.split(r'(?=\n\t\(footprint ")', t)
    n = 0
    for i, f in enumerate(parts):
        m = re.match(r'\n\t\(footprint "([^"]+)"', f)
        if not m or m.group(1) not in MODELS:
            continue
        name, _, replace = MODELS[m.group(1)]
        f = re.sub(r'\n\t\t\(model "\$\{KIPRJMOD\}/3d/[^"]*"(?:.|\n)*?\n\t\t\)', '', f)        # ours, from an earlier run
        if replace:
            f = re.sub(r'\n\t\t\(model "[^"]*"(?:.|\n)*?\n\t\t\)', '', f)
        model = (f'\n\t\t(model "${{KIPRJMOD}}/3d/{name}"\n\t\t\t(offset (xyz 0 0 0))\n\t\t\t(scale (xyz 1 1 1))'
                 f'\n\t\t\t(rotate (xyz 0 0 0))\n\t\t)')
        k = f.rstrip().rfind(')')
        parts[i] = f[:k].rstrip() + model + '\n\t)' + f[k + 1:]
        n += 1
    open(PCB, 'w').write(''.join(parts))
    print(f'models attached to {n} footprints')


if __name__ == '__main__':
    main()
