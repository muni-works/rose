"""nerv v0.3 local symbols and footprints, from datasheet pin tables (no KiCad library part exists).

    python3 lib/gen_lib.py      -> lib/nerv.kicad_sym, nerv.pretty/*.kicad_mod

| symbol       | pin table                                         | footprint                                   |
|--------------|---------------------------------------------------|---------------------------------------------|
| TPS48111Q1   | SLUSEE5E Table 5-1 p.5-6 (DGX-19, no pin 16)       | nerv:TI_DGX0019A_VSSOP-19 (generated)       |
| ISOUSB211    | SLLSFC5D Table 4-1 p.3-4 (DP-28 SSOP)              | nerv:TI_DP0028A_SSOP-28_7.5x10.3mm (gen.)   |
| TPS26750     | SLVSH67 Table 4-1 p.4, Fig 4-1 (RSM-32, pin 21 NC) | Package_DFN_QFN:QFN-32-1EP_4x4mm_P0.4mm_EP2.9x2.9mm |
| TPD4S480     | SLVSH00 Table 4-1 p.3-4 (RUK-20)                   | Package_DFN_QFN:QFN-20-1EP_3x3mm_P0.4mm_EP1.65x1.65mm |
| TPS16630PWP  | SLVSET9G Table 5-1 p.6-7 (HTSSOP-20 column)        | Package_SO:HTSSOP-20-1EP_4.4x6.5mm_P0.65mm_EP3.4x6.5mm_Mask2.75x3.43mm_ThermalVias |
| NMOS_LFPAK56 | Nexperia LFPAK56 convention: 1-3 S, 4 G, mb D      | Package_TO_SOT_SMD:LFPAK56                  |

Every land pattern here is OPEN until checked against the vendor drawing (v03/OPEN.md).
"""
import os

HERE = os.path.dirname(os.path.abspath(__file__))
V03 = os.path.dirname(HERE)
P, PI, PO, IN, OUT, BI, OC, NC = 'passive', 'power_in', 'power_out', 'input', 'output', 'bidirectional', 'open_collector', 'no_connect'

SYMS = {
    'TPS48111Q1': ('U', 'nerv:TI_DGX0019A_VSSOP-19', [
        ('1', 'EN/UVLO', IN), ('2', 'INP_G', IN), ('3', 'INP', IN), ('4', 'FLT_T', OC), ('5', 'FLT_I', OC),
        ('6', 'GND', PI), ('7', 'IMON', OUT), ('8', 'IWRN', P), ('9', 'TMR', P), ('10', 'DIODE', P),
        ('11', 'G', OUT), ('12', 'BST', P), ('13', 'SRC', P), ('14', 'PD', OUT), ('15', 'PU', OUT),
        ('17', 'CS-', IN), ('18', 'CS+', IN), ('19', 'ISCP', P), ('20', 'VS', PI)]),
    'ISOUSB211': ('U', 'nerv:TI_DP0028A_SSOP-28_7.5x10.3mm_P0.65mm', [
        ('1', 'VBUS1', PI), ('2', 'V3P3V1', PO), ('3', 'GND1', PI), ('4', 'V1P8V1', PO), ('5', 'VCC1', PI),
        ('6', 'V2OK', OUT), ('7', 'UD-', BI), ('8', 'UD+', BI), ('9', 'EQ10', IN), ('10', 'EQ11', IN),
        ('11', 'V1P8V1', P), ('12', 'GND1', PI), ('13', 'CDPENZ1', IN), ('14', 'NC', NC), ('15', 'NC', NC),
        ('16', 'CDPENZ2', IN), ('17', 'GND2', PI), ('18', 'V1P8V2', P), ('19', 'EQ21', IN), ('20', 'EQ20', IN),
        ('21', 'DD+', BI), ('22', 'DD-', BI), ('23', 'V1OK', OUT), ('24', 'VCC2', PI), ('25', 'V1P8V2', PO),
        ('26', 'GND2', PI), ('27', 'V3P3V2', PI), ('28', 'VBUS2', PI)]),
    'TPS26750': ('U', 'nerv:TI_RSM0032B_VQFN-32_4x4mm_P0.4mm_EP2.8mm', [
        ('1', 'LDO_3V3', PO), ('2', 'ADCIN1', IN), ('3', 'ADCIN2', IN), ('4', 'LDO_1V5', PO), ('5', 'GPIO0', BI),
        ('6', 'GPIO1', BI), ('7', 'GPIO2', BI), ('8', 'I2Ct_SDA', BI), ('9', 'I2Ct_SCL', IN), ('10', 'I2Ct_IRQ', OC),
        ('11', 'GND', PI), ('12', 'GND', PI), ('13', 'GPIO11', OUT), ('14', 'GND', PI), ('15', 'I2Cc_SDA', BI),
        ('16', 'I2Cc_SCL', OC), ('17', 'I2Cc_IRQ', IN), ('18', 'GPIO3', BI), ('19', 'VSYS', PI), ('20', 'POWER_PATH_EN', OUT),
        ('21', 'NC', NC), ('22', 'GPIO4/USB_P', BI), ('23', 'GPIO5/USB_N', BI), ('24', 'CC1', BI), ('25', 'CC2', BI),
        ('26', 'VBUS', PI), ('27', 'VBUS', PI), ('28', 'PP5V', PI), ('29', 'PP5V', PI), ('30', 'GPIO7', BI),
        ('31', 'GPIO6', BI), ('32', 'VIN_3V3', PI), ('33', 'EP_GND', PI)]),
    'TPD4S480': ('U', 'nerv:TI_RUK0020B_WQFN-20_3x3mm_P0.4mm_EP1.7mm', [
        ('1', 'C_SBU1', BI), ('2', 'C_SBU2', BI), ('3', 'VBIAS', P), ('4', 'C_CC1', BI), ('5', 'C_CC2', BI),
        ('6', 'RPD_G2', P), ('7', 'RPD_G1', P), ('8', 'GND', PI), ('9', 'FLT', OC), ('10', 'VPWR', PI),
        ('11', 'CC2', BI), ('12', 'CC1', BI), ('13', 'GND', PI), ('14', 'SBU2', BI), ('15', 'SBU1', BI),
        ('16', 'EPR_EN', IN), ('17', 'EPR_BLK_G', OUT), ('18', 'GND', PI), ('19', 'VBUS_LV', PO), ('20', 'VBUS', PI),
        ('21', 'EP_GND', PI)]),
    'TPS16630PWP': ('U', 'nerv:TI_PWP0020_HTSSOP-20_4.4x6.5mm_P0.65mm_EP3.4x6.5mm', [
        ('1', 'IN', PI), ('2', 'IN', P), ('3', 'IN', P), ('4', 'NC', NC), ('5', 'NC', NC), ('6', 'P_IN', PI),
        ('7', 'UVLO', IN), ('8', 'OVP', IN), ('9', 'GND', PI), ('10', 'dVdT', P), ('11', 'ILIM', P), ('12', 'MODE', IN),
        ('13', 'SHDN', IN), ('14', 'IMON', OUT), ('15', 'FLT', OC), ('16', 'PGOOD', OUT), ('17', 'NC', NC),
        ('18', 'OUT', PO), ('19', 'OUT', P), ('20', 'OUT', P), ('21', 'EP_GND', PI)]),
    # KiCad's stock symbol has the exposed pad (29) as NC, so the loon's EP->GND was dropped and the router
    # tied the pad to GND anyway (a parity short). Same pins, EP as VSS. Verify EP = VSS vs DS20006624.
    'MCP251863_9PX': ('U', 'Package_DFN_QFN:VQFN-28-1EP_5x5mm_P0.5mm_EP3.25x3.25mm', [
        ('1', 'RXCAN', IN), ('2', 'CLKO', OUT), ('3', '~{INT}', OUT), ('4', 'OSC2', OUT), ('5', 'OSC1', IN),
        ('6', 'NC', NC), ('7', 'VSS', PI), ('8', '~{INT1}', OUT), ('9', '~{INT0}', OUT), ('10', 'GND', PI),
        ('11', 'RXD', OUT), ('12', 'NC', NC), ('13', 'VCC', PI), ('14', 'VIO', PI), ('15', 'NC', NC),
        ('16', 'CANL', BI), ('17', 'CANH', BI), ('18', 'STBY', IN), ('19', 'NC', NC), ('20', 'TXD', OUT),
        ('21', 'NC', NC), ('22', 'SCK', IN), ('23', 'SDI', IN), ('24', 'SDO', OUT), ('25', '~{CS}', IN),
        ('26', 'VDD', PI), ('28', 'TXCAN', OUT), ('29', 'EP_VSS', PI)]),
    'NMOS_LFPAK56': ('Q', 'Package_TO_SOT_SMD:LFPAK56', [
        ('1', 'S', P), ('2', 'S', P), ('3', 'S', P), ('4', 'G', IN), ('5', 'D', P)]),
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


def footprint(name, descr, pads, body, court):
    bx, by = body
    cx, cy = court
    lines = [f'(footprint "{name}"\n  (version 20241229)\n  (generator "gen_lib.py")\n  (layer "F.Cu")\n  (descr "{descr}")\n  (attr smd)',
             f'  (property "Reference" "REF**" (at 0 {-cy - 1:.2f} 0) (layer "F.SilkS") (effects (font (size 1 1) (thickness 0.15))))',
             f'  (property "Value" "{name}" (at 0 {cy + 1:.2f} 0) (layer "F.Fab") (effects (font (size 1 1) (thickness 0.15))))',
             f'  (fp_rect (start {-bx:.3f} {-by:.3f}) (end {bx:.3f} {by:.3f}) (stroke (width 0.1) (type solid)) (fill no) (layer "F.Fab"))',
             f'  (fp_rect (start {-cx:.3f} {-cy:.3f}) (end {cx:.3f} {cy:.3f}) (stroke (width 0.05) (type solid)) (fill no) (layer "F.CrtYd"))',
             f'  (fp_circle (center {-bx - 0.6:.3f} {-by:.3f}) (end {-bx - 0.45:.3f} {-by:.3f}) (stroke (width 0.15) (type solid)) (fill yes) (layer "F.SilkS"))']
    lines += pads
    lines.append(')')
    open(os.path.join(V03, 'nerv.pretty', name + '.kicad_mod'), 'w').write('\n'.join(lines) + '\n')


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
    # DP0028A (SLLSFC5D p.~38): 7.5 mm body, 10.3 mm lead span, 0.65 mm pitch; land 2.0 x 0.45 at 9.3 mm row pitch (SLLSFC5D p.40, IPC-7351 standard; checked)
    pads = []
    for n in range(1, 29):
        if n <= 14:
            pads.append(pad(n, -4.65, (n - 7.5) * 0.65, 2.0, 0.45))
        else:
            pads.append(pad(n, 4.65, (21.5 - n) * 0.65, 2.0, 0.45))
    footprint('TI_DP0028A_SSOP-28_7.5x10.3mm_P0.65mm', 'TI DP0028A SSOP-28 wide body, SLLSFC5D; land OPEN', pads, (3.75, 5.15), (5.95, 5.45))

    # RSM0032B (TPS26750, SLVSH67 p.65-66): pads 0.55 x 0.2 at x/y +-1.925, 0.4 pitch, EP 2.8 x 2.8 (checked)
    pads = []
    for n in range(1, 33):
        k = (n - 1) % 8; o = -1.4 + 0.4 * k
        if n <= 8: pads.append(pad(n, -1.925, o, 0.55, 0.2))
        elif n <= 16: pads.append(pad(n, o, 1.925, 0.2, 0.55))
        elif n <= 24: pads.append(pad(n, 1.925, -o, 0.55, 0.2))
        else: pads.append(pad(n, -o, -1.925, 0.2, 0.55))
    pads.append(pad(33, 0, 0, 2.8, 2.8))
    footprint('TI_RSM0032B_VQFN-32_4x4mm_P0.4mm_EP2.8mm', 'TI RSM VQFN-32 4x4, SLVSH67 land pattern (checked)', pads, (2.0, 2.0), (2.5, 2.5))
    # RUK0020B (TPD4S480, SLVSH00 p.25-26): pads 0.6 x 0.2 at +-1.4, 0.4 pitch, EP 1.7 x 1.7 (checked)
    pads = []
    for n in range(1, 21):
        k = (n - 1) % 5; o = -0.8 + 0.4 * k
        if n <= 5: pads.append(pad(n, -1.4, o, 0.6, 0.2))
        elif n <= 10: pads.append(pad(n, o, 1.4, 0.2, 0.6))
        elif n <= 15: pads.append(pad(n, 1.4, -o, 0.6, 0.2))
        else: pads.append(pad(n, -o, -1.4, 0.2, 0.6))
    pads.append(pad(21, 0, 0, 1.7, 1.7))
    footprint('TI_RUK0020B_WQFN-20_3x3mm_P0.4mm_EP1.7mm', 'TI RUK WQFN-20 3x3, SLVSH00 land pattern (checked)', pads, (1.5, 1.5), (2.0, 2.0))
    # PWP0020 (TPS16630, SLVSET9G p.41-43): pads 1.5 x 0.45 at +-2.9, 0.65 pitch; pad 21 copper 3.4 x 6.5,
    # mask/paste opening 2.96 x 2.96, 0.3 mm vias at x {-1.3,0,1.3} x y {-2.6..2.6 step 1.3} (checked)
    pads = []
    for n in range(1, 21):
        if n <= 10: pads.append(pad(n, -2.9, -2.925 + 0.65 * (n - 1), 1.5, 0.45))
        else: pads.append(pad(n, 2.9, 2.925 - 0.65 * (n - 11), 1.5, 0.45))
    pads.append('  (pad "21" smd rect (at 0 0) (size 3.4 6.5) (layers "F.Cu"))')
    pads.append('  (pad "21" smd rect (at 0 0) (size 2.96 2.96) (layers "F.Cu" "F.Paste" "F.Mask"))')
    for x in (-1.3, 0, 1.3):
        for y in (-2.6, -1.3, 0, 1.3, 2.6):
            pads.append(f'  (pad "21" thru_hole circle (at {x} {y}) (size 0.6 0.6) (drill 0.3) (layers "*.Cu"))')
    footprint('TI_PWP0020_HTSSOP-20_4.4x6.5mm_P0.65mm_EP3.4x6.5mm', 'TI PWP HTSSOP-20, SLVSET9G land pattern (checked)', pads, (2.2, 3.25), (3.85, 3.6))


if __name__ == '__main__':
    write_lib()
    write_fps()
    print('ok')
