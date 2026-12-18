"""kore v0's symbol and footprint library, generated from pin tables (adapted from brain/lib/gen_lib.py).

    python3 lib/gen_lib.py

| symbol        | from                                                       | footprint                                  |
|---------------|------------------------------------------------------------|--------------------------------------------|
| RK3588        | rk3588_pins.csv (datasheet Rev 1.1 Table 2-1, by rk3588_parse.py) | kore:Rockchip_FCBGA-1088_23x23mm_P0.65mm (generated) |
| LPDDR5_315    | lpddr5_pins.csv (see lpddr5 source note)                   | kore:LPDDR5_FBGA-315 (generated, if table present) |
| RK806-1       | rk806_pins.csv (copied from brain)                         | ArtInChip QFN-68                           |
| RK860         | as brain                                                   | kore:Rockchip_WLCSP-20 (generated)         |
| eMMC_153      | emmc_153_pins.csv (copied from brain)                      | LFBGA-153                                  |
| SODIMM260_EDGE| Jetson/RK1 260-pin edge, P1..P260                          | kore:SODIMM-260_Edge (generated, [G] geometry) |

Repeated pin names stack (one visible, rest hidden), so every ball is still a pin.
"""
import csv, json, os, re
from collections import OrderedDict

HERE = os.path.dirname(os.path.abspath(__file__))
KORE = os.path.dirname(HERE)
PRETTY = os.path.join(KORE, 'kore.pretty')
JEDEC = 'ABCDEFGHJKLMNPRTUVWY'
ROWS = list(JEDEC) + ['A' + r for r in JEDEC] + ['B' + r for r in JEDEC]


def table(name, key='ball'):
    lines = [l for l in open(os.path.join(HERE, name)) if not l.startswith('#')]
    return [(r[key], r['name']) for r in csv.DictReader(lines)]


# small parts: pin tables lib/<key>_pins.csv, each headed by a '# source' line from the vendor datasheet
SMALL = [  # (key, symbol, footprint)
    ('pi6c557_05b', 'PI6C557-05B', 'Package_SO:TSSOP-20_4.4x6.5mm_P0.65mm'),
    ('lsf0108', 'LSF0108', 'Package_DFN_QFN:DHVQFN-20-1EP_2.5x4.5mm_P0.5mm_EP1x3mm'),
    ('lsf0102', 'LSF0102', 'Package_SO:VSSOP-8_2.3x2mm_P0.5mm'),
    ('tps25947', 'TPS25947', 'kore:Texas_RPW0010A_VQFN-HR-10_2x2mm'),
    ('hym8563', 'HYM8563', 'Package_SO:TSSOP-8_4.4x3mm_P0.65mm'),
    ('rtl8211f', 'RTL8211F', 'Package_DFN_QFN:QFN-40-1EP_5x5mm_P0.4mm_EP3.6x3.6mm'),
]


def rpw_footprint(name):
    """TI RPW0010A (VQFN-HR 2x2, 10 pins) [G geometry: hybrid pads approximated as 0.25x0.5 leads at 0.5 mm,
    IN/OUT as wide pads]; replace with TI's land pattern before layout."""
    pads = []
    for i, p in enumerate((1, 2, 3, 4)):            # left column, top to bottom
        pads.append((str(p), -0.85, -0.75 + i * 0.5, 0.5, 0.25))
    for i, p in enumerate((10, 9, 8, 7)):           # right column
        pads.append((str(p), 0.85, -0.75 + i * 0.5, 0.5, 0.25))
    pads += [('5', 0, 0.45, 0.9, 0.35), ('6', 0, -0.45, 0.9, 0.35)]
    out = [f'(footprint "{name}"', '\t(version 20241229)', '\t(generator "kore gen_lib.py")', '\t(layer "F.Cu")',
           '\t(descr "TI RPW0010A VQFN-HR 2x2 mm [G geometry]")', '\t(attr smd)',
           '\t(property "Reference" "REF**" (at 0 -1.8 0) (layer "F.SilkS") (effects (font (size 0.6 0.6) (thickness 0.1))))',
           f'\t(property "Value" "{name}" (at 0 1.8 0) (layer "F.Fab") (effects (font (size 0.6 0.6) (thickness 0.1))))']
    for n, x, y, w, h in pads:
        out.append(f'\t(pad "{n}" smd rect (at {x} {y}) (size {w} {h}) (layers "F.Cu" "F.Paste" "F.Mask"))')
    out.append(')')
    os.makedirs(PRETTY, exist_ok=True)
    open(os.path.join(PRETTY, name + '.kicad_mod'), 'w').write('\n'.join(out) + '\n')


RK860 = [('A1', 'VSEL'), ('A2', 'EN'), ('A3', 'SCL'), ('A4', 'VOUT'), ('B1', 'SDA'), ('B2', 'GND'), ('B3', 'GND'),
         ('B4', 'AGND'), ('C1', 'GND'), ('C2', 'GND'), ('C3', 'GND'), ('C4', 'GND'), ('D1', 'VIN'), ('D2', 'VIN'),
         ('D3', 'LX'), ('D4', 'LX'), ('E1', 'VIN'), ('E2', 'VIN'), ('E3', 'LX'), ('E4', 'LX')]


SY8089 = [('1', 'EN'), ('2', 'GND'), ('3', 'LX'), ('4', 'VIN'), ('5', 'FB')]       # ROCK 5C sheet 23, U2303
SGM2576 = [('1', 'VOUT'), ('2', 'GND'), ('3', 'OCB'), ('4', 'EN'), ('5', 'IN')]    # ROCK 5C sheet 23, U2304


def stem(name):
    """Stacking key: VSS_12 -> VSS, VDD_CPU_BIG0_3 -> VDD_CPU_BIG0; a unique signal stays itself."""
    m = re.match(r'^((?:A?VSS|VDD|AVDD|VCC|PMUIO\d|VCCIO\d)[A-Z0-9_]*?)_(\d+)$', name)
    return m.group(1) if m else name


def ptype(name):
    if re.match(r'^(PLDO\d|NLDO\d)$', name):
        return 'power_out'
    if re.match(r'^(VOUT\d*|FB\d*|SW\d*|LX|VDC|VCCIO|OCB)$', name):
        return 'passive'
    if 'VSS' in name:
        return 'power_in'
    if name == 'RESERVED':
        return 'passive'
    if re.match(r'^(A?VSS|GND|AGND|EPAD|VSSQ)', name) or re.match(r'^(VDD|VCC|AVDD|PMUIO|VIN$|IN$)', name):
        return 'power_in'
    if 'GPIO' not in name and re.search(r'(VDD|VCC|AVCC|PMUIO|EMMCIO_1V8|OSC_1V8|PMU_0V75)', name):
        return 'power_in'
    if name in ('DNU', 'NC') or name.startswith('NC_'):
        return 'no_connect'
    return 'bidirectional'


def symbol(sym, pins, fp, value=None, ref='U'):
    """One-unit box: signals down the left (then right), stacked rails on the right."""
    groups = OrderedDict()
    for num, name in pins:
        key = stem(name) if ptype(name) != 'no_connect' else f'{name}_{num}'    # no-connect balls stay apart
        groups.setdefault(key, []).append((num, name))
    sigs = sorted((k for k, v in groups.items() if ptype(v[0][1]) != 'power_in'), key=natural)
    rails = sorted((k for k, v in groups.items() if ptype(v[0][1]) == 'power_in'), key=lambda k: ('SS' in k or 'GND' in k, k))
    half = (len(sigs) + 1) // 2 if len(sigs) > 24 else len(sigs)
    left, right = sigs[:half], sigs[half:] + [None] + rails
    step, plen = 2.54, 5.08
    rows = max(len(left), len(right))
    longest = max(len(k) for k in groups)
    w = max(20.32, round((longest * 1.27 * 2 + 10) / 2.54) * 2.54)
    h = (rows + 1) * step
    out = []

    def pin(num, name, x, y, ang, et, hide):
        h_ = ' (hide yes)' if hide else ''
        out.append(f'\t\t\t(pin {et} line (at {x:.2f} {y:.2f} {ang}) (length {plen}){h_} '
                   f'(name "{name}" (effects (font (size 1.27 1.27)))) (number "{num}" (effects (font (size 1.27 1.27)))))')

    top = h / 2 - step
    for side, col, x, ang in ((0, left, -w / 2 - plen, 0), (1, right, w / 2 + plen, 180)):
        for i, k in enumerate(col):
            if k is None:
                continue
            for j, (num, name) in enumerate(groups[k]):
                pin(num, k if len(groups[k]) > 1 else name, x, top - i * step, ang, ptype(name), j > 0)
    value = value or sym
    head = [f'\t(symbol "{sym}"', '\t\t(exclude_from_sim no) (in_bom yes) (on_board yes)',
            f'\t\t(property "Reference" "{ref}" (at 0 {h / 2 + 1.27:.2f} 0) (effects (font (size 1.27 1.27))))',
            f'\t\t(property "Value" "{value}" (at 0 {-h / 2 - 1.27:.2f} 0) (effects (font (size 1.27 1.27))))',
            f'\t\t(property "Footprint" "{fp}" (at 0 0 0) (effects (font (size 1.27 1.27)) (hide yes)))',
            f'\t\t(symbol "{sym}_0_1"',
            f'\t\t\t(rectangle (start {-w / 2:.2f} {h / 2:.2f}) (end {w / 2:.2f} {-h / 2:.2f}) (stroke (width 0.254) (type default)) (fill (type background)))',
            '\t\t)', f'\t\t(symbol "{sym}_1_1"']
    return head + out + ['\t\t)', '\t)']


def natural(s):
    return [int(t) if t.isdigit() else t for t in re.split(r'(\d+)', s)]


def bga_footprint(name, descr, balls, rows, pitch_x, pitch_y, ncols, nrows, pad, body_w, body_h, mask=0.05):
    def pos(ball):
        m = re.match(r'([A-Z]+)(\d+)$', ball)
        r, c = rows.index(m.group(1)), int(m.group(2)) - 1
        return round((c - (ncols - 1) / 2) * pitch_x, 4), round((r - (nrows - 1) / 2) * pitch_y, 4)
    bw, bh = body_w / 2, body_h / 2
    out = [f'(footprint "{name}"', '\t(version 20241229)', '\t(generator "kore gen_lib.py")', '\t(layer "F.Cu")',
           f'\t(descr "{descr}")', '\t(attr smd)',
           f'\t(property "Reference" "REF**" (at 0 {-bh - 1.2:.2f} 0) (layer "F.SilkS") (effects (font (size 0.8 0.8) (thickness 0.12))))',
           f'\t(property "Value" "{name}" (at 0 {bh + 1.2:.2f} 0) (layer "F.Fab") (effects (font (size 0.8 0.8) (thickness 0.12))))',
           f'\t(fp_rect (start {-bw} {-bh}) (end {bw} {bh}) (stroke (width 0.1) (type solid)) (layer "F.Fab") (fill no))',
           f'\t(fp_rect (start {-bw - 0.25} {-bh - 0.25}) (end {bw + 0.25} {bh + 0.25}) (stroke (width 0.05) (type solid)) (layer "F.CrtYd") (fill no))',
           f'\t(fp_circle (center {-bw - 0.45} {-bh - 0.45}) (end {-bw - 0.33} {-bh - 0.45}) (stroke (width 0.25) (type solid)) (layer "F.SilkS") (fill solid))']
    for b in balls:
        x, y = pos(b)
        out.append(f'\t(pad "{b}" smd circle (at {x} {y}) (size {pad} {pad}) (layers "F.Cu" "F.Paste" "F.Mask") (solder_mask_margin {mask}))')
    out.append(')')
    os.makedirs(PRETTY, exist_ok=True)
    open(os.path.join(PRETTY, name + '.kicad_mod'), 'w').write('\n'.join(out) + '\n')
    return f'kore:{name}'


def sodimm_edge(name):
    """260 gold fingers, 0.5 mm pitch per side: odd pins top (F.Cu), even pins bottom (B.Cu).
    Geometry is JEDEC DDR4 SO-DIMM-like [G]: pad 0.3 x 2.5 mm, key gap after pin 144 [G];
    check against the Jetson Orin Nano/NX module drawing before layout."""
    out = [f'(footprint "{name}"', '\t(version 20241229)', '\t(generator "kore gen_lib.py")', '\t(layer "F.Cu")',
           '\t(descr "Jetson/RK1 260-pin SO-DIMM card edge, 0.5 mm pitch per side [G geometry]")', '\t(attr smd)',
           '\t(property "Reference" "REF**" (at 0 -3 0) (layer "F.SilkS") (effects (font (size 0.8 0.8) (thickness 0.12))))',
           f'\t(property "Value" "{name}" (at 0 3 0) (layer "F.Fab") (effects (font (size 0.8 0.8) (thickness 0.12))))']
    for p in range(1, 261):
        i = (p - 1) // 2
        x = round(-32.25 + i * 0.5 + (0.0 if i < 72 else 1.0) + (0.25 if p % 2 == 0 else 0), 3)
        layer = '"F.Cu" "F.Mask"' if p % 2 else '"B.Cu" "B.Mask"'
        out.append(f'\t(pad "{p}" smd rect (at {x} 0) (size 0.3 2.5) (layers {layer}))')
    out.append(')')
    os.makedirs(PRETTY, exist_ok=True)
    open(os.path.join(PRETTY, name + '.kicad_mod'), 'w').write('\n'.join(out) + '\n')
    return f'kore:{name}'


def main():
    syms = []
    soc = table('rk3588_pins.csv')
    assert len(soc) == 1088, len(soc)
    fp = bga_footprint('Rockchip_FCBGA-1088_23x23mm_P0.65mm',
                       'Rockchip RK3588 FCBGA1088, 23x23 mm [S LCSC/JLC], 34x34 @ 0.65 mm, NSMD 0.30 mm [E]',
                       [b for b, _ in soc], ROWS, 0.65, 0.65, 34, 34, 0.30, 23.0, 23.0)
    syms += symbol('RK3588', soc, fp)
    if os.path.exists(os.path.join(HERE, 'lpddr5_pins.csv')):
        dram = table('lpddr5_pins.csv')
        rows = sorted({re.match(r'[A-Z]+', b).group() for b, _ in dram}, key=lambda r: (len(r), r))
        cols = max(int(re.search(r'\d+$', b).group()) for b, _ in dram)
        geo = json.load(open(os.path.join(HERE, 'lpddr5_geometry.json')))
        fp = bga_footprint(geo['name'], geo['descr'], [b for b, _ in dram], rows, geo['px'], geo['py'],
                           cols, len(rows), geo['pad'], geo['w'], geo['h'])
        syms += symbol('LPDDR5', dram, fp)
    pmic = table('rk806_pins.csv', key='pin')
    assert len(pmic) == 69
    syms += symbol('RK806-1', pmic, 'Package_DFN_QFN:ArtInChip_QFN-68-1EP_7x7mm_P0.35mm_EP5.49x5.49mm_ThermalVias')
    fp = bga_footprint('Rockchip_WLCSP-20_1.65x2.05mm_P0.4mm', 'Rockchip RK860 WLCSP20, 4x5 @ 0.4 mm (datasheet Rev 1.6 Fig.6-1)',
                       [b for b, _ in RK860], list('ABCDE'), 0.4, 0.4, 4, 5, 0.2, 1.65, 2.05, mask=0.04)
    syms += symbol('RK860', RK860, fp)
    syms += symbol('SY8089', SY8089, 'Package_TO_SOT_SMD:SOT-23-5')
    syms += symbol('SGM2576', SGM2576, 'Package_TO_SOT_SMD:SOT-23-5')
    syms += symbol('eMMC_153', table('emmc_153_pins.csv'), 'Package_BGA:LFBGA-153_11.5x13mm_Layout14x14_P0.5mm')
    rpw_footprint('Texas_RPW0010A_VQFN-HR-10_2x2mm')
    for key, sym, fp in SMALL:
        syms += symbol(sym, table(f'{key}_pins.csv', key='pin'), fp)
    syms += symbol('SODIMM260_EDGE', [(str(i), f'P{i}') for i in range(1, 261)], sodimm_edge('SODIMM-260_Edge'), ref='J')
    lib = ['(kicad_symbol_lib', '\t(version 20241209)', '\t(generator "kore gen_lib.py")'] + syms + [')']
    open(os.path.join(HERE, 'kore.kicad_sym'), 'w').write('\n'.join(lib) + '\n')
    print('ok:', ', '.join(re.findall(r'^\t\(symbol "([^"]+)"$', '\n'.join(lib), re.M)))


if __name__ == '__main__':
    main()
