"""nerv (85x56) local symbols and footprints, from datasheet pin tables (no KiCad library part).

    python3 lib/gen_lib.py      -> lib/nerv.kicad_sym, nerv.pretty/*.kicad_mod

| symbol / footprint | source |
|---|---|
| TPS48111Q1, MCP251863_9PX, NMOS_LFPAK56, TI_DGX0019A | carried from nerv v0.3 (limb-controller/v03/lib/gen_lib.py) |
| LM5122 | SNVS954H Pin Functions p.4-5, 24-pin HTSSOP column (NC 3,7,20,21; EP = PGND/AGND plane) |
| TPS23881B1 | SLVSF... Table 5-1 + Fig 5-1 (RTQ 56-pin VQFN); AUTO = 52 per the pinout figure |
| BEL_0826_1X1T_HS, Bel_0826-1X1T-HS-F | Bel drawing 08261X1THS-F rev A: schematic p.2, footprint p.4 |
| AMASS_XT30PW22_M | Amass XT30PW(2+2)-M.G spec land; pin map = torc A24 (LAYOUT_NOTES.md) |
| AMASS_XT90PW22_M | Amass XT90PW(2+2)-M.G.Y spec sheet p.2 land (fixed 2026-12-17: signals 0.65/4.65 face-side, slots at 9.40) |
| Fuse_Littelfuse_456_40A | Littelfuse 456 series datasheet, 40 A recommended pad layout |
| DP83TC812 | TI SNLS654D (Rev. D, July 2026) Table 5-1 pin functions, RHA0036A (VQFN-36 6x6, EP 3.7 = pin 37) |
| ELRS_RP1_PADS | PLACEHOLDER castellated 4-pad land for an RP1-class ELRS RX (OPEN) |
"""
import os

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.dirname(HERE)
P, PI, PO, IN, OUT, BI, OC, NC = 'passive', 'power_in', 'power_out', 'input', 'output', 'bidirectional', 'open_collector', 'no_connect'

SYMS = {
    'TPS48111Q1': ('U', 'nerv:TI_DGX0019A_VSSOP-19', [
        ('1', 'EN/UVLO', IN), ('2', 'INP_G', IN), ('3', 'INP', IN), ('4', 'FLT_T', OC), ('5', 'FLT_I', OC),
        ('6', 'GND', PI), ('7', 'IMON', OUT), ('8', 'IWRN', P), ('9', 'TMR', P), ('10', 'DIODE', P),
        ('11', 'G', OUT), ('12', 'BST', P), ('13', 'SRC', P), ('14', 'PD', OUT), ('15', 'PU', OUT),
        ('17', 'CS-', IN), ('18', 'CS+', IN), ('19', 'ISCP', P), ('20', 'VS', PI)]),
    'MCP251863_9PX': ('U', 'Package_DFN_QFN:VQFN-28-1EP_5x5mm_P0.5mm_EP3.25x3.25mm', [
        ('1', 'RXCAN', IN), ('2', 'CLKO', OUT), ('3', '~{INT}', OC), ('4', 'OSC2', OUT), ('5', 'OSC1', IN),
        ('6', 'NC', NC), ('7', 'VSS', PI), ('8', '~{INT1}', OUT), ('9', '~{INT0}', OUT), ('10', 'GND', PI),
        ('11', 'RXD', OUT), ('12', 'NC', NC), ('13', 'VCC', PI), ('14', 'VIO', PI), ('15', 'NC', NC),
        ('16', 'CANL', BI), ('17', 'CANH', BI), ('18', 'STBY', IN), ('19', 'NC', NC), ('20', 'TXD', IN),
        ('21', 'NC', NC), ('22', 'SCK', IN), ('23', 'SDI', IN), ('24', 'SDO', 'tri_state'), ('25', '~{CS}', IN),
        ('26', 'VDD', PI), ('28', 'TXCAN', OUT), ('29', 'EP_VSS', PI)]),
    'NMOS_LFPAK56': ('Q', 'Package_TO_SOT_SMD:LFPAK56', [
        ('1', 'S', P), ('2', 'S', P), ('3', 'S', P), ('4', 'G', IN), ('5', 'D', P)]),
    'LM5122': ('U', 'Package_SO:HTSSOP-24-1EP_4.4x7.8mm_P0.65mm_EP3.4x7.8mm_Mask2.4x4.68mm_ThermalVias', [
        ('1', 'SYNCOUT', OUT), ('2', 'OPT', IN), ('3', 'NC', NC), ('4', 'CSN', IN), ('5', 'CSP', IN), ('6', 'VIN', PI),
        ('7', 'NC', NC), ('8', 'UVLO', IN), ('9', 'SS', P), ('10', 'SYNCIN/RT', IN), ('11', 'AGND', PI), ('12', 'FB', IN),
        ('13', 'COMP', OUT), ('14', 'SLOPE', P), ('15', 'MODE', IN), ('16', 'RES', P), ('17', 'PGND', PI), ('18', 'LO', OUT),
        ('19', 'VCC', PO), ('20', 'NC', NC), ('21', 'NC', NC), ('22', 'SW', P), ('23', 'HO', OUT), ('24', 'BST', P),
        ('25', 'EP', PI)]),
    'TPS23881B1': ('U', 'Package_DFN_QFN:QFN-56-1EP_8x8mm_P0.5mm_EP5.6x5.6mm_ThermalVias', [
        ('1', 'GAT1', OUT), ('2', 'SEN1', IN), ('3', 'DRAIN1', IN), ('4', 'KSENSA', IN), ('5', 'DRAIN2', IN), ('6', 'SEN2', IN),
        ('7', 'GAT2', OUT), ('8', 'GAT3', OUT), ('9', 'SEN3', IN), ('10', 'DRAIN3', IN), ('11', 'KSENSB', IN), ('12', 'DRAIN4', IN),
        ('13', 'SEN4', IN), ('14', 'GAT4', OUT), ('15', 'NC', NC), ('16', 'NC', NC), ('17', 'VPWR', PI), ('18', 'NC', NC),
        ('19', 'NC', NC), ('20', 'TEST4', P), ('21', 'AGND', PI), ('22', 'NC', NC), ('23', 'TEST1', P), ('24', 'TEST2', P),
        ('25', 'TEST3', P), ('26', 'TEST0', P), ('27', 'NC', NC), ('28', 'NC', NC), ('29', 'GAT5', OUT), ('30', 'SEN5', IN),
        ('31', 'DRAIN5', IN), ('32', 'KSENSC', IN), ('33', 'DRAIN6', IN), ('34', 'SEN6', IN), ('35', 'GAT6', OUT), ('36', 'GAT7', OUT),
        ('37', 'SEN7', IN), ('38', 'DRAIN7', IN), ('39', 'KSENSD', IN), ('40', 'DRAIN8', IN), ('41', 'SEN8', IN), ('42', 'GAT8', OUT),
        ('43', 'VDD', PI), ('44', '~{RESET}', IN), ('45', '~{INT}', OC), ('46', 'DGND', PI), ('47', 'TEST5', P), ('48', 'A1', IN),
        ('49', 'A2', IN), ('50', 'A3', IN), ('51', 'A4', IN), ('52', 'AUTO', BI), ('53', 'SCL', IN), ('54', 'SDAI', IN),
        ('55', 'SDAO', OUT), ('56', 'OSS', IN), ('57', 'EP', PI)]),
    'DP83TC812': ('U', 'Package_DFN_QFN:QFN-36-1EP_6x6mm_P0.5mm_EP3.7x3.7mm_ThermalVias', [
        ('1', 'MDC', IN), ('2', '~{INT}', OC), ('3', '~{RESET}', IN), ('4', 'XO', OUT), ('5', 'XI', IN),
        ('6', 'LED_1/GPIO_1', BI), ('7', 'VSLEEP', PI), ('8', 'WAKE', BI), ('9', 'PIN_9', P), ('10', 'INH', OC),
        ('11', 'VDDA', PI), ('12', 'TRD_P', BI), ('13', 'TRD_M', BI), ('14', 'RX_ER', BI), ('15', 'CRS_DV', BI),
        ('16', 'CLKOUT/GPIO_2', BI), ('17', 'GND_ESC', P), ('18', 'GND_ESC', P), ('19', 'DNC', NC), ('20', 'DNC', NC),
        ('21', 'PIN_21', P), ('22', 'VDDMAC', PI), ('23', 'RX_D3', BI), ('24', 'RX_D2', BI), ('25', 'RX_D1', BI),
        ('26', 'RX_D0', BI), ('27', 'RX_CLK', OUT), ('28', 'TX_CLK', BI), ('29', 'TX_EN', IN), ('30', 'TX_D3', IN),
        ('31', 'TX_D2', IN), ('32', 'TX_D1', IN), ('33', 'TX_D0', IN), ('34', 'VDDIO', PI), ('35', 'LED_0/GPIO_0', BI),
        ('36', 'MDIO', BI), ('37', 'GND', PI)]),
    # Bel 0826-1X1T-HS-F, drawing 08261X1THS-F rev A p.2: TRDn = PHY-side pairs (TRD1 -> RJ 1/2, TRD2 -> 3/6,
    # TRD3 -> 4/5, TRD4 -> 7/8), TRCTn = PHY-side centre taps, VC1-4 = line-side centre taps (PoE), LEDs 17-20
    'BEL_0826_1X1T_HS': ('J', 'nerv:Bel_0826-1X1T-HS-F', [
        ('11', 'TRD1+', BI), ('10', 'TRD1-', BI), ('12', 'TRCT1', P), ('4', 'TRD2+', BI), ('5', 'TRD2-', BI), ('6', 'TRCT2', P),
        ('3', 'TRD3+', BI), ('2', 'TRD3-', BI), ('1', 'TRCT3', P), ('8', 'TRD4+', BI), ('9', 'TRD4-', BI), ('7', 'TRCT4', P),
        ('13', 'VC1', P), ('14', 'VC2', P), ('15', 'VC3', P), ('16', 'VC4', P),
        ('17', 'LED1-', P), ('18', 'LED1+', P), ('19', 'LED2_19', P), ('20', 'LED2_20', P), ('SH', 'SHIELD', P)]),
}


def symbol(name, ref, fp, pins):
    n = len(pins)
    half = (n + 1) // 2
    left, right = pins[:half], pins[half:]
    h = max(len(left), len(right)) * 2.54 + 2.54
    w = 15.24
    top = h / 2
    out = [f'\t(symbol "{name}"\n\t\t(exclude_from_sim no) (in_bom yes) (on_board yes)',
           f'\t\t(property "Reference" "{ref}" (at 0 {top + 2.54:.2f} 0) (effects (font (size 1.27 1.27))))',
           f'\t\t(property "Value" "{name}" (at 0 {-top - 2.54:.2f} 0) (effects (font (size 1.27 1.27))))',
           f'\t\t(property "Footprint" "{fp}" (at 0 0 0) (effects (font (size 1.27 1.27)) (hide yes)))',
           f'\t\t(symbol "{name}_0_1"\n\t\t\t(rectangle (start {-w:.2f} {top:.2f}) (end {w:.2f} {-top:.2f}) (stroke (width 0.254) (type default)) (fill (type background)))\n\t\t)',
           f'\t\t(symbol "{name}_1_1"']
    for side, lst in ((-1, left), (1, right)):
        for i, (num, pname, typ) in enumerate(lst):
            y = top - 2.54 * (i + 1)
            x = side * (w + 5.08)
            ang = 0 if side < 0 else 180
            out.append(f'\t\t\t(pin {typ} line (at {x:.2f} {y:.2f} {ang}) (length 5.08) (name "{pname}" (effects (font (size 1.27 1.27)))) (number "{num}" (effects (font (size 1.27 1.27)))))')
    out.append('\t\t)\n\t)')
    return '\n'.join(out)


def write_lib():
    body = '\n'.join(symbol(k, *v) for k, v in SYMS.items())
    open(os.path.join(HERE, 'nerv.kicad_sym'), 'w').write(
        f'(kicad_symbol_lib\n\t(version 20241209)\n\t(generator "gen_lib.py")\n{body}\n)\n')


def pad(num, x, y, w, h):
    return (f'  (pad "{num}" smd roundrect (at {x:.3f} {y:.3f}) (size {w:.3f} {h:.3f}) '
            f'(layers "F.Cu" "F.Paste" "F.Mask") (roundrect_rratio 0.25))')


def footprint(name, descr, pads, body, court, rect=None):
    """body/court: half-sizes about the origin; rect (x0, y0, x1, y1) instead places an off-centre body (connectors)."""
    bx, by = body
    cx, cy = court
    lines = [f'(footprint "{name}"\n  (version 20241229)\n  (generator "gen_lib.py")\n  (layer "F.Cu")\n  (descr "{descr}")\n  (attr smd)',
             f'  (property "Reference" "REF**" (at 0 {-cy - 1:.2f} 0) (layer "F.SilkS") (effects (font (size 1 1) (thickness 0.15))))',
             f'  (property "Value" "{name}" (at 0 {cy + 1:.2f} 0) (layer "F.Fab") (effects (font (size 1 1) (thickness 0.15))))',
             f'  (fp_rect (start {-bx:.3f} {-by:.3f}) (end {bx:.3f} {by:.3f}) (stroke (width 0.1) (type solid)) (fill no) (layer "F.Fab"))',
             f'  (fp_rect (start {-cx:.3f} {-cy:.3f}) (end {cx:.3f} {cy:.3f}) (stroke (width 0.05) (type solid)) (fill no) (layer "F.CrtYd"))',
             f'  (fp_circle (center {-bx - 0.6:.3f} {-by:.3f}) (end {-bx - 0.45:.3f} {-by:.3f}) (stroke (width 0.15) (type solid)) (fill yes) (layer "F.SilkS"))']
    if rect:                                 # off-centre body: replace the centred Fab/CrtYd rects
        x0, y0, x1, y1 = rect
        lines[3] = f'  (fp_rect (start {x0:.3f} {y0:.3f}) (end {x1:.3f} {y1:.3f}) (stroke (width 0.1) (type solid)) (fill no) (layer "F.Fab"))'
        lines[4] = f'  (fp_rect (start {x0 - 0.25:.3f} {y0 - 0.25:.3f}) (end {x1 + 0.25:.3f} {y1 + 0.25:.3f}) (stroke (width 0.05) (type solid)) (fill no) (layer "F.CrtYd"))'
        lines[5] = f'  (fp_circle (center {x1 + 0.8:.3f} {y0:.3f}) (end {x1 + 0.95:.3f} {y0:.3f}) (stroke (width 0.15) (type solid)) (fill yes) (layer "F.SilkS"))'
    lines += pads
    lines.append(')')
    open(os.path.join(ROOT, 'nerv.pretty', name + '.kicad_mod'), 'w').write('\n'.join(lines) + '\n')


def th(num, x, y, size, drill, shape='circle'):
    return (f'  (pad "{num}" thru_hole {shape} (at {x:.3f} {y:.3f}) (size {size:.3f} {size:.3f}) (drill {drill:.3f}) '
            f'(layers "*.Cu" "*.Mask"))')


def write_fps():
    # DGX0019A (SLUSEE5E p.~37 land pattern): 20 positions, 0.5 mm pitch, pads 1.45 x 0.3, rows 4.4 mm apart; pin 16 absent
    pads = []
    for n in range(1, 21):
        if n == 16:
            continue
        if n <= 10:
            pads.append(pad(n, -2.2, (n - 5.5) * 0.5, 1.45, 0.3))
        else:
            pads.append(pad(n, 2.2, (15.5 - n) * 0.5, 1.45, 0.3))
    footprint('TI_DGX0019A_VSSOP-19', 'TI DGX0019A VSSOP-19 (20-pos, pin 16 removed), SLUSEE5E', pads, (1.5, 2.55), (3.2, 2.85))
    # XT30PW(2+2)-M: origin on power pin 1; +y toward the signal pins; signals stacked toward the
    # mating face (-x). Offsets 1.23 / 3.23 read from an ambiguous dimension: meter-check (as torc A24).
    pads = [th(1, 0, 0, 3.2, 1.9), th(2, 0, 5.0, 3.2, 1.9), th(3, -1.23, 8.85, 1.6, 1.0), th(4, -3.23, 8.85, 1.6, 1.0)]
    footprint('AMASS_XT30PW22_M', 'Amass XT30PW(2+2)-M.G, 1 VBUS 2 GND 3 CAN_H 4 CAN_L (torc A24 map); mating face at -x', pads, (6.0, 7.8), (6.5, 8.3),
              rect=(-11.73, -3.50, 0.80, 12.00))   # body from the Amass/EasyEDA model (C19268030), pin-aligned exactly
    # XT90PW(2+2)-M.G.Y: power 2x D3.8 holes 10.9 apart (pin 1 = +), signals D1.8 on the centreline,
    # 4.65 / 9.40 behind the power row (OPEN), holding tabs 2x 1.5x0.6 at 18.9 apart, 15.2 back (drilled 1.7).
    # Amass XT90PW(2+2)-M.G.Y spec sheet p.2 (安装孔尺寸示意图), re-read 2026-12-17: power holes D3.8, 10.90 apart; signal
    # holes D1.8 on the centreline at 0.65 and 4.65 mm from the power row, on the MATING-FACE side; two 1.50 x 0.60
    # hold-down slots 18.90 apart at 9.40. Body 20.8 x 27.6, 10.2 tall; rear wall ~3.0 behind the power row (27.6 -
    # 15.2 - 9.4). Face at -y. CAN_H on the hole nearer the rear (0.65), CAN_L on 4.65 (XT30 rule; check hart harness).
    slot = lambda x, y: (f'  (pad "MP" thru_hole oval (at {x:.3f} {y:.3f}) (size 1.200 2.100) (drill oval 0.600 1.500) '
                         f'(layers "*.Cu" "*.Mask"))')
    pads = [th(1, -5.45, 0, 6.0, 3.8), th(2, 5.45, 0, 6.0, 3.8),   # + side as before: confirm against the + mark on a part
            th(3, 0, -0.65, 2.6, 1.8), th(4, 0, -4.65, 2.6, 1.8),
            slot(-9.45, -9.40), slot(9.45, -9.40)]
    footprint('AMASS_XT90PW22_M', 'Amass XT90PW(2+2)-M.G.Y, 1 + 2 - 3 CAN_H 4 CAN_L; spec p.2 land; mating face at -y', pads, (10.4, 13.8), (11.0, 16.5),
              rect=(-10.40, -24.60, 10.40, 3.00))
    # Littelfuse 456 series 40 A (0456040.DR): recommended pad layout, pads 3.79 x 5.65, gap 5.72, 13.3 overall
    pads = [pad(1, -4.755, 0, 3.79, 5.65), pad(2, 4.755, 0, 3.79, 5.65)]
    footprint('Fuse_Littelfuse_456_40A', 'Littelfuse NANO2 456 series 40 A, datasheet recommended pad layout', pads, (6.25, 2.22), (7.0, 3.1))
    # PLACEHOLDER: RP1-class ELRS RX on 4 castellated pads, 2.54 pitch (module land OPEN)
    pads = [pad(n, -3.81 + 2.54 * (n - 1), 0, 1.6, 2.4) for n in range(1, 5)]
    footprint('ELRS_RP1_PADS', 'PLACEHOLDER ELRS nano RX: 1 5V 2 GND 3 TX(rx out) 4 RX', pads, (6.5, 5.5), (7.0, 6.0))
    # Bel 0826-1X1T-HS-F recommended footprint (drawing p.4, component side, inches): origin on the centreline at
    # the D3.25 post row, +y toward the pins (away from the mouth). Pins 1-16 D0.89, LEDs D1.02, shield D1.57.
    # Pin x positions inferred from the 0.080 pitch / 0.040 stagger (17 under 7, 20 under 12): re-check before fab.
    i = 25.4
    pads = []
    for n, x in zip(range(1, 7), (-0.200, -0.120, -0.040, 0.040, 0.120, 0.200)):
        pads.append(th(n, x * i, 0.600 * i, 1.3, 0.89))
    for n, x in zip(range(7, 13), (-0.240, -0.160, -0.080, 0.080, 0.160, 0.240)):
        pads.append(th(n, x * i, 0.700 * i, 1.3, 0.89))
    for n, x, y in ((13, -0.220, 0.320), (15, -0.220, 0.260), (14, 0.220, 0.320), (16, 0.220, 0.260)):
        pads.append(th(n, x * i, y * i, 1.3, 0.89))
    for n, x in zip(range(17, 21), (-0.240, -0.140, 0.140, 0.240)):
        pads.append(th(n, x * i, 0.800 * i, 1.6, 1.02))
    pads += [th('SH', -0.3175 * i, -0.125 * i, 2.3, 1.57), th('SH', 0.3175 * i, -0.125 * i, 2.3, 1.57)]
    pads += [f'  (pad "" np_thru_hole circle (at {x * i:.3f} 0) (size 3.25 3.25) (drill 3.25) (layers "*.Cu" "*.Mask"))' for x in (-0.25, 0.25)]
    footprint('Bel_0826-1X1T-HS-F', 'Bel 0826-1X1T-HS-F 4PPoE 100 W MagJack, drawing 08261X1THS-F rev A', pads, (8.2, 16.4), (8.9, 17.0),
              rect=(-9.50, -11.58, 9.50, 21.82))   # body from the EasyEDA model of the HT-F sibling (C3179450); face at -y


if __name__ == '__main__':
    write_lib()
    write_fps()
    print('ok')
