"""Attach 3D models to kore.kicad_pcb: VRML boxes for packages KiCad has no model for [E heights].

    python3 models3d.py        (after vcad export; writes 3d/*.wrl and patches kore.kicad_pcb in place)
"""
import os, re

HERE = os.path.dirname(os.path.abspath(__file__))
PCB = os.path.join(HERE, 'kore.kicad_pcb')
D = os.path.join(HERE, '3d')
# footprint: (x, y, z mm, colour, die/lid (x, y, z) or None)  heights [E]
BOX = {
    'kore:Rockchip_FCBGA-1088_23x23mm_P0.65mm': (23, 23, 1.2, (0.12, 0.35, 0.18), (13, 13, 0.75)),   # substrate + die
    'kore:Micron_TFBGA-315_12.4x15mm': (12.4, 15, 1.0, (0.10, 0.10, 0.11), None),
    'kore:Rockchip_WLCSP-20_1.65x2.05mm_P0.4mm': (1.65, 2.05, 0.5, (0.25, 0.25, 0.28), None),
    'kore:Texas_RPW0010A_VQFN-HR-10_2x2mm': (2, 2, 0.75, (0.10, 0.10, 0.11), None),
    'Inductor_SMD:L_Taiyo-Yuden_MD-3030': (3, 3, 1.5, (0.30, 0.30, 0.32), None),
    'Package_DFN_QFN:DHVQFN-20-1EP_2.5x4.5mm_P0.5mm_EP1x3mm': (2.5, 4.5, 0.85, (0.10, 0.10, 0.11), None),
    'Package_BGA:LFBGA-153_11.5x13mm_Layout14x14_P0.5mm': (11.5, 13, 1.0, (0.10, 0.10, 0.11), None),
}
U = 2.54   # KiCad VRML unit = 0.1 in


def shape(x, y, z, z0, c):
    return (f'Transform {{ translation 0 0 {(z0 + z / 2) / U:.4f} children [ Shape {{ appearance Appearance {{ material Material '
            f'{{ diffuseColor {c[0]} {c[1]} {c[2]} specularColor 0.2 0.2 0.2 shininess 0.3 }} }} '
            f'geometry Box {{ size {x / U:.4f} {y / U:.4f} {z / U:.4f} }} }} ] }}\n')


def main():
    os.makedirs(D, exist_ok=True)
    paths = {}
    for fp, (x, y, z, c, die) in BOX.items():
        name = fp.split(':')[1] + '.wrl'
        body = '#VRML V2.0 utf8\n' + shape(x, y, z, 0, c)
        if die:
            body += shape(die[0], die[1], die[2], z, (0.55, 0.57, 0.60))
        open(os.path.join(D, name), 'w').write(body)
        paths[fp] = '${KIPRJMOD}/3d/' + name
    t = open(PCB).read()
    parts = re.split(r'(?=\n\t\(footprint ")', t)
    n = 0
    for i, f in enumerate(parts):
        m = re.match(r'\n\t\(footprint "([^"]+)"', f)
        if not m or m.group(1) not in paths:
            continue
        f = re.sub(r'\n\t\t\(model "[^"]*"(?:.|\n)*?\n\t\t\)', '', f)
        model = f'\n\t\t(model "{paths[m.group(1)]}"\n\t\t\t(offset (xyz 0 0 0))\n\t\t\t(scale (xyz 1 1 1))\n\t\t\t(rotate (xyz 0 0 0))\n\t\t)'
        k = f.rstrip().rfind(')')
        parts[i] = f[:k].rstrip() + model + '\n\t)' + f[k + 1:]
        n += 1
    open(PCB, 'w').write(''.join(parts))
    print(f'models attached to {n} footprints')


if __name__ == '__main__':
    main()
