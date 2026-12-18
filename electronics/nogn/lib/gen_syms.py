"""Generate lib/nxhat.kicad_sym: symbols for the NX hat parts that KiCad's library lacks.
Pin numbers/names from the TI datasheets named per symbol; SO-DIMM pinout from
lib/orin_sodimm_pins.tsv (Antmicro jetson-orin-baseboard rev 1.3.4 som.kicad_sch, Apache-2.0;
UNVERIFIED against NVIDIA's Orin NX/Nano pinmux, see OPEN.md)."""
import os
T = {'pi': 'power_in', 'po': 'power_out', 'i': 'input', 'o': 'output', 'b': 'bidirectional',
     'p': 'passive', 'oc': 'open_collector', 'nc': 'no_connect'}
# name: (source, footprint, [(num, name, type, side)])  side L/R
def pins(spec):
    out = []
    for tok in spec.split():
        num, name, ty, side = tok.split('|')
        out.append((num, name, ty, side))
    return out
SYMS = {
 'LM5145': ('SNVSAI4B Table 6-1', 'Package_DFN_QFN:Texas_RGY_R-PVQFN-N20_EP2.05x3.05mm_ThermalVias', pins(
   '20|VIN|pi|L 1|EN/UVLO|i|L 2|RT|p|L 3|SS/TRK|p|L 4|COMP|o|L 5|FB|i|L 8|SYNCIN|i|L 7|SYNCOUT|o|L '
   '17|BST|p|R 18|HO|o|R 19|SW|p|R 13|LO|o|R 11|ILIM|p|R 14|VCC|po|R 10|PGOOD|oc|R 6|AGND|pi|R 12|PGND|pi|R '
   '9|NC|nc|R 16|NC|nc|R 15|EP|nc|R 21|PAD|p|R')),
 'BQ25713': ('SLUSD83C Table 7-1', 'Package_DFN_QFN:Texas_RSN_WQFN-32-1EP_4x4mm_P0.4mm_EP2.8x2.8mm_ThermalVias', pins(
   '1|VBUS|pi|L 3|ACP|i|L 2|ACN|i|L 4|CHRG_OK|oc|L 5|OTG/VAP|i|L 6|ILIM_HIZ|i|L 8|IADPT|p|L 9|IBAT|o|L '
   '10|PSYS|o|L 11|~{PROCHOT}|oc|L 12|SDA|b|L 13|SCL|i|L 14|CMPIN|i|L 15|CMPOUT|oc|L 16|COMP1|p|L 17|COMP2|p|L '
   '18|CELL_BATPRESZ|i|R 19|SRN|i|R 20|SRP|i|R 21|BATDRV|o|R 22|VSYS|i|R 23|SW2|p|R 24|HIDRV2|o|R 25|BTST2|p|R '
   '26|LODRV2|o|R 27|PGND|pi|R 28|REGN|po|R 29|LODRV1|o|R 30|BTST1|p|R 31|HIDRV1|o|R 32|SW1|p|R 7|VDDA|p|R 33|PAD|pi|R')),
 'BQ77915': ('SLUSCU0L Table 7-1', 'Package_SO:TSSOP-24_4.4x7.8mm_P0.65mm', pins(
   '1|VDD|pi|L 2|AVDD|po|L 3|VC5|i|L 4|VC4|i|L 5|VC3|i|L 6|VC2|i|L 7|VC1|i|L 8|VC0|i|L 9|VSS|pi|L 10|SRP|i|L 11|SRN|i|L '
   '12|DSG|o|R 13|CHG|o|R 14|LD|i|R 15|LPWR|o|R 16|CBI|i|R 17|OCDP|i|R 18|TS|i|R 19|VTB|o|R 20|CCFG|i|R 21|CBO|o|R '
   '22|PRES|i|R 23|CTRC|i|R 24|CTRD|i|R')),
 'FTSH120_VBAT': ('Samtec FTSH-120-01-L-DV-K, pins 5-6 not landed (54 V creepage)', 'nxhat:Samtec_FTSH-120-01-L-DV-K_VBAT', pins(
   '1|P1|p|L 2|P2|p|R 3|P3|p|L 4|P4|p|R 7|P7|p|L 8|P8|p|R 9|P9|p|L 10|P10|p|R 11|P11|p|L 12|P12|p|R 13|P13|p|L 14|P14|p|R 15|P15|p|L 16|P16|p|R 17|P17|p|L 18|P18|p|R 19|P19|p|L 20|P20|p|R 21|P21|p|L 22|P22|p|R 23|P23|p|L 24|P24|p|R 25|P25|p|L 26|P26|p|R 27|P27|p|L 28|P28|p|R 29|P29|p|L 30|P30|p|R 31|P31|p|L 32|P32|p|R 33|P33|p|L 34|P34|p|R 35|P35|p|L 36|P36|p|R 37|P37|p|L 38|P38|p|R 39|P39|p|L 40|P40|p|R')),
 'TPS25751D': ('SLVSH93A Table 5-1', 'Package_DFN_QFN:Texas_REF0038A_WQFN-38-2EP_6x4mm_P0.4', pins(
   '23|VBUS_IN|pi|L 28|CC1|b|L 29|CC2|b|L 26|GPIO4/USB_P|b|L 27|GPIO5/USB_N|b|L '
   '38|VIN_3V3|pi|L 34|PP5V|p|L 32|VBUS|p|L 2|ADCIN1|i|L 3|ADCIN2|i|L 1|LDO_3V3|po|L 4|LDO_1V5|po|L '
   '20|PPHV|p|R 15|DRAIN|p|R 30|DRAIN|p|R 9|I2Ct_SCL|i|R 8|I2Ct_SDA|b|R 10|~{I2Ct_IRQ}|oc|R '
   '17|I2Cc_SCL|b|R 16|I2Cc_SDA|b|R 18|~{I2Cc_IRQ}|i|R 5|GPIO0|b|R 6|GPIO1|b|R 7|GPIO2|b|R 19|GPIO3|b|R 36|GPIO7|b|R '
   '37|GPIO6|b|R 13|GPIO11|b|R 11|GND|pi|R 12|GND|p|R 14|GND|p|R 31|GND|p|R 39|GND_PAD|p|R 40|DRAIN_PAD|p|R')),
 'TPS56C215': ('SLVSD05 Table 4-1 (RNN)', 'Package_DFN_QFN:Texas_RNN0018A', pins(
   '2|VIN|pi|L 11|VIN|p|L 15|EN|i|L 14|SS|p|L 18|MODE|i|L 13|FB|i|L 12|AGND|pi|L '
   '1|BOOT|p|R 6|SW|p|R 7|SW|p|R 17|VREG5|po|R 16|PGOOD|oc|R 3|PGND|pi|R 4|PGND|p|R 5|PGND|p|R 8|PGND|p|R 9|PGND|p|R 10|PGND|p|R')),
 'TPS629210': ('SLVSGE0B Table 6-1', 'Package_TO_SOT_SMD:SOT-583-8', pins(
   '6|VIN|pi|L 7|EN|i|L 8|MODE/S-CONF|i|L 5|GND|pi|L 4|SW|p|R 3|VOS|i|R 1|FB/VSET|i|R 2|PG|oc|R')),
 'TPS22918': ('SLVSDF4 pin functions', 'Package_TO_SOT_SMD:SOT-23-6', pins(
   '1|VIN|pi|L 3|ON|i|L 2|GND|pi|L 6|VOUT|po|R 5|QOD|p|R 4|CT|p|R')),
 'TPS2372_4': ('SLUSCM4B pin functions (RGW)', 'Package_DFN_QFN:Texas_RGW0020A_VQFN-20-1EP_5x5mm_P0.65mm_EP3.15x3.15mm_ThermalVias', pins(
   '1|VDD|pi|L 2|DEN|b|L 3|CLSA|o|L 6|CLSB|o|L 7|REF|o|L 8|AMPS_CTL|o|L 9|MPS_DUTY|i|L 10|AUTCLS|i|L 4|VSS|pi|L 5|VSS|p|L 21|EP_VSS|p|L '
   '11|RTN|p|R 12|RTN|p|R 13|PG|oc|R 16|IRSHDL_EN|i|R 17|~{TPL}|oc|R 18|~{TPH}|oc|R 19|~{BT}|oc|R 14|NC|nc|R 15|NC|nc|R 20|NC|nc|R')),
 'MAX9296A': ('19-100424 Rev 0 pin description (verify vs current ADI rev)', 'Package_DFN_QFN:TQFN-48-1EP_7x7mm_P0.5mm_EP5.1x5.1mm_ThermalVias', pins(
   '17|SIOAP|b|L 18|SIOAN|b|L 6|SIOBP|b|L 5|SIOBN|b|L 1|PWDNB|i|L 2|MFP0|b|L 3|MFP1|b|L 4|MFP2/CFG0|b|L 8|MFP3/CFG1|b|L 9|MFP4|b|L '
   '10|MFP11_SDA|b|L 11|MFP12_SCL|b|L 21|MFP5|b|L 22|MFP6|b|L 27|MFP7|b|L 28|MFP8|b|L 45|MFP9|b|L 46|MFP10|b|L 12|X1/OSC|i|L 13|X2|o|L 15|XRES|p|L 14|RSVD|nc|L '
   '7|VDD18|pi|L 16|VDD18|p|L 19|CAP_VDD|p|L 20|VDD|pi|L 23|VTERM|pi|L 24|VDDIO|pi|L 49|EP_GND|pi|L '
   '31|DA0P|o|R 32|DA0N|o|R 35|DA1P|o|R 36|DA1N|o|R 25|DA2P|o|R 26|DA2N|o|R 29|DA3P|o|R 30|DA3N|o|R 33|CKAP|o|R 34|CKAN|o|R '
   '37|DB0P|o|R 38|DB0N|o|R 41|DB1P|o|R 42|DB1N|o|R 43|DB2P|o|R 44|DB2N|o|R 47|DB3P|o|R 48|DB3N|o|R 39|CKBP|o|R 40|CKBN|o|R')),
 'RJ45_BEL_0826_1X1T_HS': ('Bel 08261X1THS-F Rev A drawing (VCx-to-pair: verify)', 'nxhat:RJ45_Bel_0826-1X1T-HS-F', pins(
   '11|TRD1+|b|L 10|TRD1-|b|L 12|TRCT1|p|L 4|TRD2+|b|L 5|TRD2-|b|L 6|TRCT2|p|L 3|TRD3+|b|L 2|TRD3-|b|L 1|TRCT3|p|L 8|TRD4+|b|L 9|TRD4-|b|L 7|TRCT4|p|L '
   '13|VC1|p|R 14|VC2|p|R 15|VC3|p|R 16|VC4|p|R 18|LED1+|p|R 17|LED1-|p|R 19|LED2a|p|R 20|LED2b|p|R 21|SH|p|R 22|SH|p|R')),
 'DP83822': ('SNLS505H Table 5-1 (RHB)', 'Package_DFN_QFN:Texas_RHB0032E_VQFN-32-1EP_5x5mm_P0.5mm_EP3.45x3.45mm', pins(
   '3|TX_EN/TX_CTRL|i|L 4|TX_D0|i|L 5|TX_D1|i|L 6|TX_D2|i|L 7|TX_D3|i|L 2|TX_CLK|o|L 30|RX_D0|b|L 31|RX_D1|b|L 32|RX_D2|b|L 1|RX_D3/GPIO3|b|L '
   '26|RX_DV/RX_CTRL|b|L 27|CRS/CRS_DV|b|L 28|RX_ER|b|L 29|COL/GPIO2|b|L 25|RX_CLK|o|L 23|XI|i|L 22|XO|o|L 19|MDIO|b|L 20|MDC|i|L '
   '18|~{RESET}|i|L 8|INT/~{PWDN}|oc|L 12|TD_P|b|R 11|TD_M|b|R 10|RD_P|b|R 9|RD_M|b|R 16|RBIAS|p|R 17|LED_0|b|R 24|LED_1/GPIO1|b|R '
   '14|AVD|pi|R 21|VDDIO|pi|R 33|GND_PAD|pi|R 13|NC|nc|R 15|NC|nc|R')),
 'DP83TC812S': ('SNLS654D Table 5-1 (RHA 36)', 'nxhat:Texas_RHA0036_VQFN-36-1EP_6x6mm_P0.5mm_EP3.7x3.7mm', pins(
   '29|TX_EN/TX_CTRL|i|L 33|TX_D0/TX_M|i|L 32|TX_D1/TX_P|i|L 31|TX_D2|i|L 30|TX_D3|i|L 28|TX_CLK|b|L 26|RX_D0|b|L 25|RX_D1|b|L 24|RX_D2/RX_P|b|L '
   '23|RX_D3/RX_M|b|L 15|RX_DV/CRS_DV|b|L 14|RX_ER|b|L 27|RX_CLK|o|L 16|CLKOUT/GPIO_2|b|L 5|XI|i|L 4|XO|o|L 36|MDIO|b|L 1|MDC|i|L '
   '3|~{RESET}|i|L 2|~{INT}|oc|L 12|TRD_P|b|R 13|TRD_M|b|R 8|WAKE|b|R 10|INH|oc|R 35|LED_0/GPIO_0|b|R 6|LED_1/GPIO_1|b|R '
   '11|VDDA|pi|R 7|VSLEEP|pi|R 34|VDDIO|pi|R 22|VDDMAC|pi|R 21|CAP21|p|R 17|GND_ESC|p|R 18|GND_ESC|p|R 37|GND_PAD|pi|R '
   '9|TO_PIN21|p|R 19|DNC|nc|R 20|DNC|nc|R')),
 'CMC_4': ('2-line common-mode choke, Murata DLW32MH201XK2 (windings 1-4, 2-3: verify)', 'nxhat:CMC_Murata_DLW32MH', pins(
   '1|A1|p|L 2|B1|p|L 4|A2|p|R 3|B2|p|R')),
 'LAN7801': ('DS00002123F Table 3-1/3-2 (64-SQFN 9x9; EP size not in text: verify vs Fig 16-2)', 'Package_DFN_QFN:QFN-64-1EP_9x9mm_P0.5mm_EP7.3x7.3mm_ThermalVias', pins(
   '38|USB2_DP|b|L 39|USB2_DM|b|L 40|USB3_TXDP|o|L 41|USB3_TXDM|o|L 43|USB3_RXDP|i|L 44|USB3_RXDM|i|L 29|VBUS_DET|i|L 47|~{RESET}/PME_CLEAR|i|L '
   '52|XI|i|L 53|XO|o|L 49|USBRBIAS|p|L 1|REF_REXT|p|L 2|REF_FILT|p|L 46|TEST|i|L 30|~{SUSPEND}|o|L 45|~{PME}/GPIO6|b|L 36|PME_MODE/GPIO5|b|L 35|GPIO4|b|L '
   '23|EECS/GPIO0|b|L 24|EEDI/GPIO1|b|L 25|EEDO/GPIO2|b|L 26|EECLK/GPIO3|b|L 57|TDI/GPIO7|b|L 58|TCK/GPIO8|b|L 59|TMS/GPIO9|b|L 60|TDO/GPIO10|b|L 34|NC|nc|L '
   '8|TXD0|o|R 6|TXD1|o|R 5|TXD2|o|R 4|TXD3|o|R 9|TX_CTL|o|R 10|TXC|o|R 14|RXD0|i|R 15|RXD1|i|R 16|RXD2|i|R 17|RXD3|i|R 13|RX_CTL|i|R 12|RXC|i|R '
   '19|CLK125|i|R 61|REFCLK_25/GPIO11|b|R 33|DUPLEX|i|R 55|MDIO|b|R 56|MDC|o|R 31|~{PHY_INT}|i|R 32|~{PHY_RESET}|o|R '
   '3|VDDVARIO|pi|R 7|VDDVARIO|p|R 11|VDDVARIO|p|R 18|VDDVARIO|p|R 27|VDDVARIO|p|R 48|VDDVARIO|p|R 51|VDDVARIO|p|R 50|VDD33A|pi|R 64|VDD33_REG_IN|pi|R 63|VDD25_REG_OUT|po|R '
   '21|VDD_SW_IN|pi|R 20|VDD12_SW_OUT|po|R 22|VDD12_SW_FB|i|R 28|VDD12CORE|pi|R 54|VDD12CORE|p|R 37|VDD12A|pi|R 42|VDD12A|p|R 62|VDD12A|p|R 65|VSS_PAD|pi|R')),
 'SW_DPDT': ('generic DPDT slide switch, poles A/B', 'Button_Switch_SMD:SW_DPDT_CK_JS202011JCQN', pins(
   '2|A_COM|p|L 1|A_1|p|R 3|A_2|p|R 5|B_COM|p|L 4|B_1|p|R 6|B_2|p|R')),
}
def sodimm():
    rows = [l.rstrip('\n').split('\t') for l in open(os.path.join(os.path.dirname(__file__), 'orin_sodimm_pins.tsv'))]
    out = []
    for num, name, _ in rows:
        n = int(num)
        ty = 'pi' if name in ('VDD_IN',) or name.startswith('GND') and name != 'GND(MODULE_ID)' else 'p'
        out.append((num, name.replace('*', '~').replace('(', '_').replace(')', ''), ty, 'L' if n % 2 else 'R'))
    return ('Antmicro jetson-orin-baseboard 1.3.4 (unverified vs NVIDIA)', 'Connector_PCBEdge:SODIMM-260_DDR4_H4.0-5.2_OrientationStd_Socket', out)
SYMS['SODIMM260_ORIN'] = sodimm()

def sym(name, src, fp, pl):
    L = [p for p in pl if p[3] == 'L']; R = [p for p in pl if p[3] == 'R']
    n = max(len(L), len(R)); w = 15.24 if name != 'SODIMM260_ORIN' else 25.4
    h = n * 2.54
    s = [f'  (symbol "{name}" (exclude_from_sim no) (in_bom yes) (on_board yes)',
         f'    (property "Reference" "U" (at 0 {h/2+2.54:.2f} 0) (effects (font (size 1.27 1.27))))',
         f'    (property "Value" "{name}" (at 0 {-h/2-2.54:.2f} 0) (effects (font (size 1.27 1.27))))',
         f'    (property "Footprint" "{fp}" (at 0 0 0) (effects (font (size 1.27 1.27)) hide))',
         f'    (property "Datasheet" "{src}" (at 0 0 0) (effects (font (size 1.27 1.27)) hide))',
         f'    (symbol "{name}_0_1" (rectangle (start {-w/2} {h/2+1.27:.2f}) (end {w/2} {-h/2-1.27:.2f}) (stroke (width 0.254) (type default)) (fill (type background))))',
         f'    (symbol "{name}_1_1"']
    for side, lst in (('L', L), ('R', R)):
        for i, (num, nm, ty, _) in enumerate(lst):
            y = h/2 - 1.27 - i*2.54
            x = -w/2 - 2.54 if side == 'L' else w/2 + 2.54
            rot = 0 if side == 'L' else 180
            hide = ' hide' if False else ''
            s.append(f'      (pin {T[ty]} line (at {x:.2f} {y:.2f} {rot}) (length 2.54){hide} (name "{nm}" (effects (font (size 1.0 1.0)))) (number "{num}" (effects (font (size 1.0 1.0)))))')
    s.append('    )'); s.append('  )')
    return '\n'.join(s)
out = ['(kicad_symbol_lib (version 20241209) (generator "nxhat_gen_syms")']
for k, (src, fp, pl) in SYMS.items():
    out.append(sym(k, src, fp, pl))
out.append(')')
open(os.path.join(os.path.dirname(__file__), 'nxhat.kicad_sym'), 'w').write('\n'.join(out) + '\n')
print(len(SYMS), 'symbols')
