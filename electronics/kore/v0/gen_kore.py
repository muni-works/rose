"""kore v0 from tables: an RK3588 SO-DIMM 260 compute module in the Jetson / Turing RK1 pin map.

    python3 lib/gen_lib.py && python3 gen_kore.py     (writes kore.loon and pinmap.csv)

The flow is brain's (../../brain/gen_brain.py): every SoC ball is looked up by function NAME in
lib/rk3588_pins.csv (RK3588 datasheet Rev 1.1, Table 2-1, parsed by lib/rk3588_parse.py), every
lookup has to match exactly one ball, and no ball is assigned twice. Nothing is typed per ball.

Sources, quoted in comments as:
  [5B]   Radxa ROCK 5B v1.423 schematic (public); [5B+] ROCK 5B+ v1.2 (LPDDR5)
  [RK1]  mainline rk3588-turing-rk1.dtsi (torvalds/linux): pcie3x4, pcie2x1l1, gmac1, i2c0/1/6
  [brain] ../../brain/gen_brain.py (RK806 + RK860 tree after ROCK 5C)
  [nogn] rose-nerv-review @ 74ce4c8 electronics/nogn/module_pins.csv
Values are labelled [S] sourced, [E] estimate, [G] guess where they are not copied from a source.
"""
import csv, os, re
from collections import defaultdict

HERE = os.path.dirname(os.path.abspath(__file__))
NOGN = os.path.join(HERE, 'lib', 'nogn_module_pins_74ce4c8.csv')

out, refs = [], defaultdict(int)


def ref(prefix):
    refs[prefix] += 1
    return f'{prefix}{refs[prefix]}'


def emit(s=''):
    out.append(s)


def q(s):
    return '"' + s.replace('"', '\\"') + '"'


def part(r, lib, val, fp, pins):
    flat = ' '.join(f'{q(p)} {q(n)}' for p, n in pins if n)
    emit(f'[part {q(r)} {q(lib)} {q(val)} {q(fp)}\n  #[{flat}]]')
    return r


FP = dict(C0201='Capacitor_SMD:C_0201_0603Metric', C0402='Capacitor_SMD:C_0402_1005Metric',
          C0603='Capacitor_SMD:C_0603_1608Metric', C0805='Capacitor_SMD:C_0805_2012Metric',
          R0201='Resistor_SMD:R_0201_0603Metric', R0402='Resistor_SMD:R_0402_1005Metric',
          L0603='Inductor_SMD:L_0603_1608Metric')


def capfp(val):
    v = val.split()[0]
    return {'47u': FP['C0805'], '22u': FP['C0603'], '10u': FP['C0603'], '4.7u': FP['C0603']}.get(v, FP['C0402'])


def c(val, a, b='GND', fp=None):
    return part(ref('C'), 'Device:C', val, fp or capfp(val), [('1', a), ('2', b)])


def r(val, a, b, fp=None):
    return part(ref('R'), 'Device:R', val, fp or FP['R0402'], [('1', a), ('2', b)])


def l(val, a, b, fp):
    return part(ref('L'), 'Device:L', val, fp, [('1', a), ('2', b)])


def fb(a, b, val='120R@100MHz'):
    return part(ref('FB'), 'Device:FerriteBead_Small', val, FP['L0603'], [('1', a), ('2', b)])


def decouple(net, *vals):
    for v in vals:
        n, cv = (int(v.split('x')[0]), v.split('x')[1]) if 'x' in v else (1, v)
        for _ in range(n):
            c(cv, net, fp=FP['C0201'] if cv == '100n' else None)


def chip(r_, key, sym, val, fp, nets):
    """Place a part from lib/<key>_pins.csv by pin NAME: every name in the table must be in `nets`
    (None = no connect); stacked names (GND, AVDD10) take every pin of that name."""
    rows = [l for l in open(os.path.join(HERE, 'lib', f'{key}_pins.csv')) if not l.startswith('#')]
    tbl = [(x['pin'], x['name']) for x in csv.DictReader(rows)]
    names = {n for _, n in tbl}
    assert names == set(nets), (key, sorted(names ^ set(nets)))
    return part(r_, f'kore:{sym}', val, fp, sorted(((pn, nets[n]) for pn, n in tbl), key=lambda kv: int(kv[0])))


def flag(net):
    part(ref('PF'), 'power:PWR_FLAG', 'PWR_FLAG', '', [('1', net)])


# ---------------------------------------------------------------- SoC ball lookup
SOC = [(r_['ball'], r_['name']) for r_ in csv.DictReader(open(os.path.join(HERE, 'lib/rk3588_pins.csv')))]
assert len(SOC) == 1088
soc_net, soc_why = {}, {}


def soc_ball(tok):
    """The one ball whose datasheet name has `tok` as a whole function ('GPIO1_B3', 'I2C3_SCL_M0')."""
    m = [b for b, n in SOC if re.search(r'(^|/)' + re.escape(tok) + r'(_[a-z])?(/|$)', n)]
    assert len(m) == 1, (tok, m)
    return m[0]


def soc(tok, net):
    b = soc_ball(tok)
    assert b not in soc_net, (tok, b, soc_net[b])
    soc_net[b] = net
    soc_why[b] = tok
    return b


def gpio_of(b):
    m = re.search(r'GPIO\d_[A-D]\d', dict(SOC)[b])
    return m.group() if m else ''


# ================================================================ SO-DIMM edge: nogn's contract
# EDGE: SO-DIMM pin -> (kore net, SoC function token or None, note). The net on the module side of
# the edge; pinmap.csv records SoC ball -> pin -> nogn net. Function choices default to the RK1's
# mainline DT; where nogn needs something the RK1 DT doesn't say (CSI, HDMI, I2S, GPIOs), the
# choice is ours and marked [kore].
NOGN_PINS = {int(r_['pin']): (r_['orin_name'], r_['nogn_net']) for r_ in csv.DictReader(open(NOGN))}
# nogn 8d3582f (local, relayed) changes pins ahead of its module_pins.csv regen; drop once that lands
NOGN_PINS.update({130: ('GPIO06', 'NC'), 211: ('GPIO09/AUD_MCLK', 'HDQ_1V8')})
# nogn a624144: CAN to an MCP2562FD at Vio 1.8 V, e-stop run line, GbE MDI now NC on nogn
NOGN_PINS.update({236: ('UART2_TXD', 'DBG_UART_TX'), 238: ('UART2_RXD', 'DBG_UART_RX')})   # nogn J35, 3.3 V
NOGN_PINS.update({143: ('CAN_RX', 'CAN_RX'), 145: ('CAN_TX', 'CAN_TX'), 87: ('USB_VBUS_EN0/GPIO00', 'ESTOP_RUN_1V8')})
assert len(NOGN_PINS) == 260
edge = {}


def pin(p, net, note=''):
    assert p not in edge, p
    edge[p] = (net, note)


emit(';; kore v0: RK3588 SO-DIMM 260 module (Jetson / Turing RK1 pin map). Generated by gen_kore.py; edit there.')
emit('[let part [fn [ref lib val fp pins]')
emit('  #[[EcadSymbol ref lib val fp 0.0 0.0 0.0]')
emit('    [map [fn [pn] [EcadConn [nth pn 1] [str ref "." [nth pn 0]]]] [chunk 2 pins]]]]]')
emit()

# ---- power and ground
for p, (orin, nn) in NOGN_PINS.items():
    if orin.startswith('GND') and nn == 'GND':
        pin(p, 'GND')
    elif orin == 'VDD_IN':
        pin(p, 'VDD_IN', '5 V in, <= 3 A [nogn]')

# ---- CSI: Jetson devkit map [nogn]. CAM0 -> MIPI_CSI0 (D-PHY RX0) lanes 0/1 + CLK0, CAM1 -> MIPI_CSI1
# lanes 0/1 + CLK0 [kore]. Each 4-lane D-PHY RX runs as 2 lanes; CSI0/1 D2/D3 and CLK1 stay free.
CSI = {4: ('MIPI_CSI0_D0N', 'CAM0_D0_N'), 6: ('MIPI_CSI0_D0P', 'CAM0_D0_P'),
       16: ('MIPI_CSI0_D1N', 'CAM0_D1_N'), 18: ('MIPI_CSI0_D1P', 'CAM0_D1_P'),
       9: ('MIPI_CSI0_CLK0N', 'CAM0_CK_N'), 11: ('MIPI_CSI0_CLK0P', 'CAM0_CK_P'),
       22: ('MIPI_CSI1_D0N', 'CAM1_D0_N'), 24: ('MIPI_CSI1_D0P', 'CAM1_D0_P'),
       34: ('MIPI_CSI1_D1N', 'CAM1_D1_N'), 36: ('MIPI_CSI1_D1P', 'CAM1_D1_P'),
       28: ('MIPI_CSI1_CLK0N', 'CAM1_CK_N'), 30: ('MIPI_CSI1_CLK0P', 'CAM1_CK_P')}
for p, (tok, net) in CSI.items():
    soc(tok, net)
    pin(p, net, 'CSI D-PHY [kore]')

# ---- HDMI TX0 on the DP1 lanes (nogn drives an HDMI-A jack from them). Lane order follows the
# nogn's loon @74ce4c8 [S]: DP1_L0 -> HD_TX2, L1 -> TX1, L2 -> TX0, L3 -> CK, each through 100n series + 499R
# to GND at the jack (Antmicro pattern). So kore wires straight, no caps (5B's 220n live on nogn).
# RK3588 HDMI TX0 lane 3 = TMDS clock in TMDS mode [G: 5B routes D3 to the connector clock pins].
HDMI = {63: ('HDMI_TX0_D2N', 'DP1_L0_N'), 65: ('HDMI_TX0_D2P', 'DP1_L0_P'),
        69: ('HDMI_TX0_D1N', 'DP1_L1_N'), 71: ('HDMI_TX0_D1P', 'DP1_L1_P'),
        75: ('HDMI_TX0_D0N', 'DP1_L2_N'), 77: ('HDMI_TX0_D0P', 'DP1_L2_P'),
        81: ('HDMI_TX0_D3N', 'DP1_L3_N'), 83: ('HDMI_TX0_D3P', 'DP1_L3_P')}
for p, (tok, net) in HDMI.items():
    soc(tok, net)
    pin(p, net, 'HDMI TMDS, DC to the edge; nogn has the 100n + 499R [S nogn.loon]')
# DDC/HPD/CEC: 1.8 V GPIO-domain pins, nogn level-shifts to 5 V (its nets are *_1V8) [nogn]
for p, tok, net in ((94, 'HDMI_TX0_CEC_M0', 'HDMI_CEC_1V8'), (96, 'HDMI_TX0_HPD_M0', 'HDMI_HPD_1V8'),
                    (98, 'HDMI_TX0_SDA_M0', 'HDMI_SDA_1V8'), (100, 'HDMI_TX0_SCL_M0', 'HDMI_SCL_1V8')):
    soc(tok, net)
    pin(p, net, 'HDMI sideband, 1.8 V [5B uses the same M0 pins]')
# DDC pull-ups: nogn fits 2.2k to +1V8 on the SoC side of its shifter [S nogn.loon R173/R174]: none here
r('100k', 'HDMI_HPD_1V8', 'GND')          # [E] HPD idles low with no carrier/cable

# ---- USB 2: USB0 = OTG0 (maskrom flashing + gadget) [RK1 u2phy0_otg]; USB1 = HOST0 (EHCI) [RK1 u2phy2_host]
for p, tok, net in ((109, 'TYPEC0_USB20_OTG_DM', 'USB0_DN'), (111, 'TYPEC0_USB20_OTG_DP', 'USB0_DP'),
                    (115, 'USB20_HOST0_DM', 'USB1_DN'), (117, 'USB20_HOST0_DP', 'USB1_DP')):
    soc(tok, net)
    pin(p, net, 'USB 2.0')
# nogn passes no VBUS: tie VBUSDET high so the OTG controller sees a session (5B: 4.7k to 1.8 V) [5B]
soc('TYPEC0_USB20_VBUSDET', 'USB0_VBUSDET')
r('4.7k', 'VCC_1V8_S3', 'USB0_VBUSDET')
soc('TYPEC0_USB20_OTG_ID', 'USB0_ID')     # float = device [E]; 100k to 1.8 V keeps it defined
r('100k', 'VCC_1V8_S3', 'USB0_ID')

# ---- PCIE0 x4 Gen3 -> NVMe: pcie3x4 on the PCIe3 PHY, lanes 0/1 = PORT0, 2/3 = PORT1 [RK1/5B]
# TX pairs AC-coupled on kore (220n, the host-side caps live with the transmitter) [E: PCIe CEM]
PCIE0 = {131: ('PCIE30_PORT0_RX0N', 'PCIE0_RX0_N'), 133: ('PCIE30_PORT0_RX0P', 'PCIE0_RX0_P'),
         137: ('PCIE30_PORT0_RX1N', 'PCIE0_RX1_N'), 139: ('PCIE30_PORT0_RX1P', 'PCIE0_RX1_P'),
         149: ('PCIE30_PORT1_RX0N', 'PCIE0_RX2_N'), 151: ('PCIE30_PORT1_RX0P', 'PCIE0_RX2_P'),
         155: ('PCIE30_PORT1_RX1N', 'PCIE0_RX3_N'), 157: ('PCIE30_PORT1_RX1P', 'PCIE0_RX3_P')}
PCIE0_TX = {134: ('PCIE30_PORT0_TX0N', 'PCIE0_TX0_N'), 136: ('PCIE30_PORT0_TX0P', 'PCIE0_TX0_P'),
            140: ('PCIE30_PORT0_TX1N', 'PCIE0_TX1_N'), 142: ('PCIE30_PORT0_TX1P', 'PCIE0_TX1_P'),
            148: ('PCIE30_PORT1_TX0N', 'PCIE0_TX2_N'), 150: ('PCIE30_PORT1_TX0P', 'PCIE0_TX2_P'),
            154: ('PCIE30_PORT1_TX1N', 'PCIE0_TX3_N'), 156: ('PCIE30_PORT1_TX1P', 'PCIE0_TX3_P')}
emit(';; ---- PCIe3 x4 -> PCIE0 (NVMe); TX AC caps on kore')
for p, (tok, net) in PCIE0.items():
    soc(tok, net)
    pin(p, net, 'PCIe Gen3 x4 RX')
for p, (tok, net) in PCIE0_TX.items():
    soc(tok, net + '_SOC')
    c('220n', net + '_SOC', net, FP['C0201'])
    pin(p, net, 'PCIe Gen3 x4 TX, AC-coupled')

# ---- PCIE1 x1 -> AX210: pcie2x1l1 on combo PHY 2 (PCIE20_2) [RK1 combphy2_psu]
for p, tok, net, cap in ((167, 'PCIE20_2_RXN', 'PCIE1_RX_N', False), (169, 'PCIE20_2_RXP', 'PCIE1_RX_P', False),
                         (172, 'PCIE20_2_TXN', 'PCIE1_TX_N', True), (174, 'PCIE20_2_TXP', 'PCIE1_TX_P', True)):
    if cap:
        soc(tok, net + '_SOC')
        c('100n', net + '_SOC', net, FP['C0201'])     # Gen2: 75-200 nF [E]
    else:
        soc(tok, net)
    pin(p, net, 'PCIe Gen2 x1')

# ---- PCIe refclk. [5B]: 100 MHz XO -> Au5426 4-out HCSL buffer -> both PCIe3 PHY ports + the M.2 M-key;
# the E-key slot is clocked from the SoC's PCIE20 REFCLK pins [S]. kore follows that split:
#   PCIe3 PHY PORT0/PORT1 + NVMe slot (160/162) <- PI6C557-05B (4-out HCSL GENERATOR, 25 MHz crystal in [E],
#   "-05B" = PCIe 3.0 jitter grade [G: check datasheet]; 2,621 at CircuitHub 2026-12-17 [S]); out 3 spare.
#   AX210 slot (173/175) <- PCIE20_2_REFCLK from the SoC, as [5B] (refclk pin is "input or output" [S 5B]).
emit(';; ---- PCIe refclk: PI6C557-05B generator (PCIe3 PHY + NVMe), SoC PCIE20_2_REFCLK (Wi-Fi) [5B split]')
part(ref('Y'), 'Device:Crystal_GND24', '25MHz 3225', 'Crystal:Crystal_SMD_3225-4Pin_3.2x2.5mm',
     [('1', 'PCIECLK_X1'), ('3', 'PCIECLK_X2'), ('2', 'GND'), ('4', 'GND')])
c('12p', 'PCIECLK_X1')
c('12p', 'PCIECLK_X2')
r('10k', 'VCC3V3_PCIECLK', 'PCIE_CLK_OE')
clk_outs = [('PCIE30_PORT0_REF_CLK', 'PCIE30_P0_REFCLK'), ('PCIE30_PORT1_REF_CLK', 'PCIE30_P1_REFCLK'),
            (None, 'PCIE0_CLK')]
gen = {'VDDXD': 'VCC3V3_PCIECLK', 'VDDODA': 'VCC3V3_PCIECLK', 'GND': 'GND', 'X1': 'PCIECLK_X1', 'X2': 'PCIECLK_X2',
       'OE': 'PCIE_CLK_OE', 'PD': 'PCIE_CLK_OE', 'IREF': 'PCIECLK_IREF',
       'S0': None, 'S1': None, 'S2': 'GND',          # S2:S0 = 011 -> 100 MHz, no spread [S ds Table 2] (S0/S1 pull up inside)
       'CLK3_P': None, 'CLK3_N': None}
for i, (socpfx, net) in enumerate(clk_outs):
    for pol in ('P', 'N'):
        gen[f'CLK{i}_{pol}'] = f'{net}_{pol}_BUF'
        r('33R', f'{net}_{pol}_BUF', f'{net}_{pol}', FP['R0201'])     # [5B] 33R series
        r('49.9R 1%', f'{net}_{pol}', 'GND', FP['R0201'])             # [5B] 49.9R HCSL termination
    if socpfx:
        soc(socpfx + 'P', f'{net}_P')
        soc(socpfx + 'N', f'{net}_N')
chip(ref('U'), 'pi6c557_05b', 'PI6C557-05B', 'PI6C557-05BLEX', 'Package_SO:TSSOP-20_4.4x6.5mm_P0.65mm', gen)
r('475R 1%', 'PCIECLK_IREF', 'GND')    # RR for 50-ohm traces, IREF 2.32 mA [S ds]
decouple('VCC3V3_PCIECLK', '10u', '2x100n')
fb('VCC_3V3_S0', 'VCC3V3_PCIECLK')
pin(160, 'PCIE0_CLK_N', 'HCSL from PI6C557')
pin(162, 'PCIE0_CLK_P', 'HCSL from PI6C557')
soc('PCIE20_2_REFCLKN', 'PCIE1_CLK_N')
soc('PCIE20_2_REFCLKP', 'PCIE1_CLK_P')
pin(173, 'PCIE1_CLK_N', 'SoC PCIE20_2 refclk out [5B]')
pin(175, 'PCIE1_CLK_P', 'SoC PCIE20_2 refclk out [5B]')
for name, val in (('PCIE30_PORT0_RESREF', '200R 1%'), ('PCIE30_PORT1_RESREF', '200R 1%')):   # [5B]
    soc(name, name)
    r(val, name, 'GND')

# ---- PCIe sideband: SoC GPIOs are 1.8 V here; nogn pulls CLKREQ to +3V3_M2 (10k) and wants all five
# 3.3 V-tolerant open-drain [nogn]. One TI LSF0108 FET translator (A = 1.8 V side, B = 3.3 V side)
# carries them plus I2C1 [kore]. Functions as RK1: pcie30x4 M1 sideband; pcie2x1l1 PERST GPIO4_A2 + pcie30x1m1_0_clkreqn [S RK1 dtsi].
emit(';; ---- 1.8 V <-> 3.3 V open-drain translation (LSF0108): PCIe sideband + I2C1')
LSF = []   # (1.8 V net, 3.3 V net)
for p, tok, net in ((179, 'PCIE30X4_WAKEN_M1', 'PCIE_WAKE'), (180, 'PCIE30X4_CLKREQN_M1', 'PCIE0_CLKREQ'),
                    (181, 'GPIO4_B6', 'PCIE0_RST'), (182, 'PCIE30X1_0_CLKREQN_M1', 'PCIE1_CLKREQ'),
                    (183, 'GPIO4_A2', 'PCIE1_RST')):
    soc(tok, net + '_1V8')
    LSF.append((net + '_1V8', net))
    pin(p, net, '3.3 V open-drain via LSF0108')
# PERST# is driven by the SoC through the FET: needs a 3.3 V pull-up on the B side [E]
for net in ('PCIE0_RST', 'PCIE1_RST', 'PCIE1_CLKREQ', 'PCIE_WAKE'):
    r('10k', 'VCC_3V3_S0', net)

# ---- I2C1 (PD / IMU / ALS on nogn) and CAM_I2C: 3.3 V with 2.2k pull-ups ON THE MODULE [nogn].
# SoC: I2C3_M0 for I2C1, I2C8_M2 for CAM_I2C [kore] (i2c0/i2c1 carry the RK860s, i2c6 the RTC, as RK1).
for p, tok, net in ((189, 'I2C3_SCL_M0', 'I2C1_SCL'), (191, 'I2C3_SDA_M0', 'I2C1_SDA')):
    soc(tok, net + '_1V8')
    LSF.append((net + '_1V8', net))
    r('2.2k', 'VCC_3V3_S0', net)
    pin(p, net, '3.3 V, 2.2k on kore')
lsf = {'GND': 'GND', 'VREF_A': 'LSF_VREFA', 'VREF_B': 'LSF_VREFB', 'EN': 'LSF_EN'}
for i in range(1, 9):
    a, b = LSF[i - 1] if i <= len(LSF) else (None, None)
    lsf[f'A{i}'], lsf[f'B{i}'] = a, b
chip(ref('U'), 'lsf0108', 'LSF0108', 'LSF0108RKSR', 'Package_DFN_QFN:DHVQFN-20-1EP_2.5x4.5mm_P0.5mm_EP1x3mm', lsf)
r('200k', 'VCC_3V3_S0', 'LSF_VREFB')     # LSF: Vref_B pulled to Vcc_B through 200k, tied to EN [S TI app note]
r('0', 'LSF_VREFB', 'LSF_EN')
r('0', 'VCC_1V8_S0', 'LSF_VREFA')
c('100n', 'LSF_VREFB')
for a, _ in LSF:
    if 'I2C' in a:
        r('10k', 'VCC_1V8_S0', a)        # A-side pull-ups for I2C [E]
emit(';; CAM_I2C: second translator (LSF0102), 2.2k to 3.3 V on kore')
for p, tok, net in ((213, 'I2C8_SCL_M2', 'CAM_I2C_SCL'), (215, 'I2C8_SDA_M2', 'CAM_I2C_SDA')):
    soc(tok, net + '_1V8')
    r('2.2k', 'VCC_3V3_S0', net)
    r('10k', 'VCC_1V8_S0', net + '_1V8')
    pin(p, net, '3.3 V, 2.2k on kore')
chip(ref('U'), 'lsf0102', 'LSF0102', 'LSF0102DCUR', 'Package_SO:VSSOP-8_2.3x2mm_P0.5mm',
     {'GND': 'GND', 'VREF_A': 'VCC_1V8_S0', 'A1': 'CAM_I2C_SCL_1V8', 'A2': 'CAM_I2C_SDA_1V8',
      'B1': 'CAM_I2C_SCL', 'B2': 'CAM_I2C_SDA', 'VREF_B': 'LSF2_VREFB', 'EN': 'LSF2_VREFB'})
r('200k', 'VCC_3V3_S0', 'LSF2_VREFB')
c('100n', 'LSF2_VREFB')

# ---- I2S0 -> amps (1.8 V) [nogn]; DIN is NC on nogn but routed to the edge for the Jetson map
for p, tok, net in ((193, 'I2S0_SDO0', 'I2S0_DOUT'), (195, 'I2S0_SDI0', 'I2S0_DIN'),
                    (197, 'I2S0_LRCK', 'I2S0_FS'), (199, 'I2S0_SCLK', 'I2S0_SCLK')):
    soc(tok, net)
    pin(p, net, 'I2S0, 1.8 V (VCCIO, [5B] 1.8 V domain)')

# ---- 1.8 V GPIOs [nogn]: functions chosen from free GPIO1_A/B balls (VCCIO 1.8 V [5B]) [kore]
GPIOS = ((118, 'GPIO1_B3', 'CAM_FSYNC'), (124, 'GPIO1_A0', 'IMU_INT'), (126, 'GPIO1_A1', 'MUTE_STATUS'),
         (127, 'GPIO1_B1', 'PWR_HOLD'), (128, 'GPIO1_B2', 'PD_IRQ'),
         (212, 'GPIO1_B5', 'ALS_INT'), (216, 'GPIO1_A4', 'PRIV_LED'), (218, 'GPIO1_A6', 'DESER_PWDN'),
         (206, 'PWM0_M2', 'FAN_PWM'), (208, 'GPIO0_A4', 'FAN_TACH'))   # fan as RK1: pwm0m2 + GPIO0_A4
for p, tok, net in GPIOS:
    soc(tok, net)
    pin(p, net, 'GPIO 1.8 V')
# 211 HDQ to nogn's BQ34Z100 gauge [nogn 8d3582f]: BSS138 shifter + 10k to 1V8 on nogn, firmware bit-bangs
# HDQ, so a plain 1.8 V open-drain GPIO, not I2S MCLK. GPIO1_B4 moved here from 130 (now NC) [kore]
soc('GPIO1_B4', 'HDQ_1V8')
pin(211, 'HDQ_1V8', 'GPIO 1.8 V, open-drain HDQ; pull-up on nogn')
# CAN to nogn's MCP2562FD (Vio 1.8 V) [nogn a624144]: CAN2_M0 on GPIO3_C4/C5, VCCIO 1.8 V bank.
# CAN0_M0 / CAN2_M1 sit in PMUIO2 (3.3 V) and CAN2_M1 shares I2C1_M2 (PMIC), CAN1_M0 is on GMAC1 [kore]
soc('CAN2_RX_M0', 'CAN_RX')
soc('CAN2_TX_M0', 'CAN_TX')
pin(143, 'CAN_RX', 'CAN2_RX_M0, 1.8 V')
pin(145, 'CAN_TX', 'CAN2_TX_M0, 1.8 V')
# 87 e-stop run: held high to run; GPIO1_A3 resets pulled down (_d), so reset or float = stop.
# nogn has 100k pull-down R836 too [nogn a624144]
soc('GPIO1_A3', 'ESTOP_RUN_1V8')
pin(87, 'ESTOP_RUN_1V8', 'GPIO 1.8 V, default pull-down: low = stop')
r('10k', 'VCC_1V8_S0', 'FAN_TACH')     # open-collector tach [E]; PMUIO1 is 1.8 V

# ---- GbE: GMAC1 RGMII -> RTL8211F on the module -> MDI [RK1 gmac1, rgmii-rxid, PHY addr 1]
emit(';; ---- RTL8211F-CG (QFN-40): GMAC1 RGMII. 1.8 V RGMII as ROCK 5C [S]')
RGMII = [('GMAC1_TXD0', 'RGMII_TXD0'), ('GMAC1_TXD1', 'RGMII_TXD1'), ('GMAC1_TXD2', 'RGMII_TXD2'),
         ('GMAC1_TXD3', 'RGMII_TXD3'), ('GMAC1_TXEN', 'RGMII_TXCTL'), ('GMAC1_TXCLK', 'RGMII_TXCLK'),
         ('GMAC1_RXD0', 'RGMII_RXD0'), ('GMAC1_RXD1', 'RGMII_RXD1'), ('GMAC1_RXD2', 'RGMII_RXD2'),
         ('GMAC1_RXD3', 'RGMII_RXD3'), ('GMAC1_RXDV_CRS', 'RGMII_RXCTL'), ('GMAC1_RXCLK', 'RGMII_RXCLK'),
         ('GMAC1_MDC', 'MDC'), ('GMAC1_MDIO', 'MDIO'), ('GPIO3_B7', 'PHY_RST_L'), ('ETH1_REFCLKO_25M', 'PHY_XI_25M')]
for tok, net in RGMII:
    if net.startswith('RGMII_TX'):
        soc(tok, net + '_SOC')
        r('22R', net + '_SOC', net, FP['R0201'])     # series termination at the source [E]
    else:
        soc(tok, net)
r('1.5k', 'VCC_1V8_S0', 'MDIO')
r('10k', 'VCC_1V8_S0', 'PHY_RST_L')
c('100n', 'PHY_RST_L')
# RTL8211F-CG by pin name from the Realtek datasheet Rev 1.7 [S]; supplies, L and caps after ROCK 5C sheet 16 [5C].
# 25 MHz from the SoC's ETH1_REFCLKO drives XTAL_OUT/EXT_CLK, XTAL_IN to GND [S ds Table 2].
chip('U_PHY', 'rtl8211f', 'RTL8211F', 'RTL8211F-CG', 'Package_DFN_QFN:QFN-40-1EP_5x5mm_P0.4mm_EP3.6x3.6mm', {
    'MDIP0': 'MDI0_P', 'MDIN0': 'MDI0_N', 'MDIP1': 'MDI1_P', 'MDIN1': 'MDI1_N', 'MDIP2': 'MDI2_P', 'MDIN2': 'MDI2_N',
    'MDIP3': 'MDI3_P', 'MDIN3': 'MDI3_N', 'AVDD10': 'PHY_AVDD10', 'AVDD33': 'PHY_AVDD33', 'DVDD10': 'PHY_VDD10',
    'DVDD33': 'PHY_AVDD33', 'DVDD_RG': 'PHY_VCCIO', 'REG_OUT': 'PHY_REG_OUT', 'GND': 'GND', 'RSET': 'PHY_RSET',
    'PHYRSTB': 'PHY_RST_L', 'MDC': 'MDC', 'MDIO': 'MDIO', 'INTB/PMEB': 'PHY_INTB',
    'TXD0': 'RGMII_TXD0', 'TXD1': 'RGMII_TXD1', 'TXD2': 'RGMII_TXD2', 'TXD3': 'RGMII_TXD3',
    'TXCTL': 'RGMII_TXCTL', 'TXC': 'RGMII_TXCLK',
    'RXD0/RXDLY': 'PHY_RXD0', 'RXD1/TXDLY': 'PHY_RXD1', 'RXD2/PLLOFF': 'PHY_RXD2', 'RXD3/PHYAD0': 'PHY_RXD3',
    'RXCTL/PHYAD2': 'PHY_RXCTL', 'RXC/PHYAD1': 'PHY_RXCLK',
    'LED0/CFG_EXT': 'PHY_LED0', 'LED1/CFG_LDO0': 'PHY_LED1', 'LED2/CFG_LDO1': 'PHY_LED2',
    'CLKOUT': None, 'XTAL_IN': 'GND', 'XTAL_OUT/EXT_CLK': 'PHY_XI_25M'})
for n in ('RXD0', 'RXD1', 'RXD2', 'RXD3', 'RXCTL', 'RXCLK'):
    r('22R' if n == 'RXCLK' else '0', f'PHY_{n}', f'RGMII_{n}', FP['R0201'])    # [5C] 22R on RXC (R150)
r('2.49k 1%', 'PHY_RSET', 'GND')
r('0', 'VCC_3V3_S0', 'PHY_AVDD33')            # [5C] VCC3V3_PHY1 via 0R
r('0', 'VCC_1V8_S0', 'PHY_VCCIO')             # [5C] VCCIO_PHY1 = VCC_1V8_S0 -> 1.8 V RGMII [S]
l('2.2u', 'PHY_REG_OUT', 'PHY_VDD10', 'Inductor_SMD:L_0805_2012Metric')    # [S ds 6.8] 2.2uH
r('0', 'PHY_VDD10', 'PHY_AVDD10')             # [5C] R144 0R
decouple('PHY_AVDD33', '4.7u', '2x100n')     # [5C] C97-C99
decouple('PHY_VDD10', '4.7u', '4x100n')      # [5C] C100-C106
decouple('PHY_VCCIO', '4.7u', '100n')        # [5C] C107/C108
r('4.7k', 'VCC_3V3_S0', 'PHY_INTB')
# Straps [S ds Table 6]: external-I/O-power mode at 1.8 V = CFG_EXT 1, CFG_LDO[1:0] = 10:
#   LED0/CFG_EXT up, LED2/CFG_LDO1 up, LED1/CFG_LDO0 down (its internal default is up).
# PHYAD = 001 and RXDLY = 1 / TXDLY = 0 are the internal defaults (RK1: phy@1, rgmii-rxid) -> no resistors.
r('4.7k', 'PHY_AVDD33', 'PHY_LED0')
r('4.7k', 'PHY_AVDD33', 'PHY_LED2')
r('4.7k', 'PHY_LED1', 'GND')
for p, net in ((184, 'MDI0_N'), (186, 'MDI0_P'), (190, 'MDI1_N'), (192, 'MDI1_P'),
               (196, 'MDI2_N'), (198, 'MDI2_P'), (202, 'MDI3_N'), (204, 'MDI3_P')):
    pin(p, net, 'GbE MDI from RTL8211F; magnetics on nogn')

# ---- boot / power control
emit(';; ---- FORCE_REC (214) -> SARADC_IN0_BOOT. [5B]: 100k to VCCA_1V8, shorted to GND = USB maskrom')
soc('SARADC_IN0_BOOT', 'SARADC_IN0_BOOT')
r('100k', 'VCCA_1V8_S0', 'SARADC_IN0_BOOT')
c('1n', 'SARADC_IN0_BOOT')
r('1k', 'SARADC_IN0_BOOT', 'FORCE_REC')       # nogn's jumper grounds 214 -> ~16 mV, maskrom [E]
pin(214, 'FORCE_REC', 'low = MASKROM')

emit(';; ---- VDD_IN -> TPS25947 eFuse (EN/UVLO from POWER_EN) -> VCC_SYSIN 5 V')
# POWER_EN (237): diode-OR of VSYS_OK (100k/39k, up to ~3.5 V), POE_PGOOD, PWR_HOLD3, 100k to GND on nogn [nogn 8d3582f].
# At 3.5 V the /2 divider gives 1.75 V on EN, inside the TPS25947 EN rating [E]. TPS25947 EN/UVLO rising threshold 1.20 V [S ds VUVLO(R)] ->
# divide 3.0 V by 2: on at ~2.4 V, off < 2.2 V [E]. Current limit 4 A (R_ILM) [E: 3 A module max + margin].
chip(ref('U'), 'tps25947', 'TPS25947', 'TPS259472ARPWR', 'kore:Texas_RPW0010A_VQFN-HR-10_2x2mm',
     {'EN/UVLO': 'EFUSE_EN', 'OVCSEL': None,         # open = 5.74 V overvoltage clamp [S ds]
      'PG': 'EFUSE_PG', 'PGTH': 'EFUSE_PGTH', 'IN': 'VDD_IN', 'OUT': 'VCC_SYSIN', 'DVDT': 'EFUSE_DVDT',
      'GND': 'GND', 'ILM': 'EFUSE_ILM', 'ITIMER': 'EFUSE_ITIMER'})
r('30k', 'VCC_SYSIN', 'EFUSE_PGTH')  # PG at ~4.8 V out with a 1.2 V threshold [E]
r('10k', 'EFUSE_PGTH', 'GND')
r('10k', 'POWER_EN', 'EFUSE_EN')
r('10k', 'EFUSE_EN', 'GND')
r('825R 1%', 'EFUSE_ILM', 'GND')     # ~4 A: 0.5 A at 6.65k [S ds] -> I x R ~ 3.3 kohm*A [E]
c('22n', 'EFUSE_DVDT')               # soft-start ~2 ms [E]
c('10n', 'EFUSE_ITIMER')
decouple('VDD_IN', '2x22u', '100n')
pin(237, 'POWER_EN', 'diode-OR on nogn, up to ~3.5 V high = on; 100k to GND on nogn')
flag('VDD_IN')
flag('GND')
flag('VCC_SYSIN')
# ERC: rails fed through passives/regulators with passive output pins get a PWR_FLAG each
for _n in ['AVDD1V8_DDR_PLL_S0', 'EMMC_VDDI', 'PHY_AVDD10', 'PHY_AVDD33', 'PHY_VCCIO', 'PHY_VDD10', 'RTC_VDD', 'VCC1V8_PMU_DDR_S3', 'VCC3V3_PCIECLK', 'VCC_1V1_NLDO_S3', 'VCC_1V8_S3', 'VCC_2V0_PLDO_S3', 'VCC_3V3_PMU', 'VCC_3V3_S3', 'VDD2L_DDR_S3', 'VDD2_DDR_S3', 'VDDQ_DDR_CKE_S3', 'VDDQ_DDR_S0', 'VDD_CPU_BIG0_MEM_S0', 'VDD_CPU_BIG0_S0', 'VDD_CPU_BIG1_MEM_S0', 'VDD_CPU_BIG1_S0', 'VDD_CPU_LIT_MEM_S0', 'VDD_CPU_LIT_S0', 'VDD_DDR_S0', 'VDD_GPU_MEM_S0', 'VDD_GPU_S0', 'VDD_LOGIC_S0', 'VDD_NPU_MEM_S0', 'VDD_NPU_S0', 'VDD_VDENC_MEM_S0', 'VDD_VDENC_S0']:
    flag(_n)
decouple('VCC_SYSIN', '3x22u', '100n')

# ================================================================ RK806-1 [brain, after ROCK 5C/5B]
emit()
emit(';; ---- RK806-1 PMIC [brain]. VDC from VCC_SYSIN: powers up whenever the eFuse is on [5B]')
PMIC = {r_['pin']: r_['name'] for r_ in csv.DictReader(open(os.path.join(HERE, 'lib/rk806_pins.csv')))}
buck = {1: ('VDD_GPU_S0', '0.22u'), 2: ('VDD_CPU_LIT_S0', '0.22u'), 3: ('VDD_LOGIC_S0', '0.22u'),
        4: ('VDD_VDENC_S0', '0.22u'), 5: ('VDD_DDR_S0', '0.47u'), 6: ('VDD2_DDR_S3', '0.47u'),
        7: ('VCC_2V0_PLDO_S3', '0.47u'), 8: ('VCC_3V3_S3', '0.47u'), 9: ('VDDQ_DDR_S0', '0.47u'),
        10: ('VCC_1V8_S3', '0.47u')}
pmic = {}
for num, name in PMIC.items():
    m = re.match(r'^(VCC|SW|VOUT|FB)(\d+)$', name)
    if m and int(m.group(2)) <= 10:
        k, n = m.group(1), int(m.group(2))
        pmic[num] = {'VCC': 'VCC_SYSIN', 'SW': f'PMIC_SW{n}', 'VOUT': buck[n][0],
                     'FB': f'PMIC_FB{n}' if n in (6, 9) else None}[k]
pmic.update({
    '59': 'VCC_2V0_PLDO_S3', '64': 'VCC_SYSIN', '13': 'VCC_1V1_NLDO_S3', '9': 'VCC_1V1_NLDO_S3',
    '60': 'VCC_1V8_S0', '58': 'VCCA_1V8_S0', '57': 'VDDA_1V2_S0', '63': 'VCCA_3V3_S0', '65': 'VCCIO_SD_S0',
    '14': 'VDD_0V75_S3', '12': 'VDDA_DDR_PLL_S0', '11': 'VDDA_0V75_S0', '10': 'VDDA_0V85_S0', '8': 'PMIC_NLDO5',
    '20': 'PMIC_VCCIO', '21': 'VCC_SYSIN', '32': 'PMIC_VDC', '4': 'PWRON_L', '18': 'PMIC_SPI_CS',
    '15': 'PMIC_SPI_MOSI', '17': 'PMIC_SPI_CLK', '16': 'PMIC_PWRCTRL3', '61': 'PMIC_PWRCTRL2',
    '62': 'PMIC_SLEEP1', '39': 'PMIC_EXT_EN', '19': 'PMIC_INT_L', '40': 'PMIC_RESET_L', '69': 'GND',
    '2': None, '3': None})
assert not [n for n in PMIC if n not in pmic]
part('U_PMIC', 'kore:RK806-1', 'RK806-1', 'Package_DFN_QFN:ArtInChip_QFN-68-1EP_7x7mm_P0.35mm_EP5.49x5.49mm_ThermalVias',
     sorted(pmic.items(), key=lambda kv: int(kv[0])))
for n, (net, ind) in buck.items():
    big = n <= 4
    c('22u' if big else '10u', 'VCC_SYSIN')
    l(ind, f'PMIC_SW{n}', net, 'Inductor_SMD:L_Taiyo-Yuden_MD-3030' if big else 'Inductor_SMD:L_1008_2520Metric')
    decouple(net, *(['2x47u', '22u', '1u'] if n == 1 else ['3x22u', '1u'] if big else ['2x22u']))
    if big:
        r('100R', net, 'GND')
DDR_FB = {}   # filled by the LPDDR5 section: VDD2_DDR_S3 (FB6) and VDDQ_DDR_S0 (FB9) dividers
for net in ('VCC_1V8_S0', 'VCCA_1V8_S0', 'VDDA_1V2_S0', 'VCCA_3V3_S0', 'VCCIO_SD_S0'):
    c('1u', net)
for net in ('VDD_0V75_S3', 'VDDA_DDR_PLL_S0', 'VDDA_0V75_S0', 'VDDA_0V85_S0', 'PMIC_NLDO5'):
    c('2.2u', net)
decouple('VCC_2V0_PLDO_S3', '1u')
decouple('VCC_1V1_NLDO_S3', '2x1u')
c('1u', 'PMIC_VCCIO')
part(ref('D'), 'Device:D_Schottky', 'B5819W', 'Diode_SMD:D_SOD-123', [('1', 'PMIC_VDC_K'), ('2', 'GND')])
c('4.7u', 'VCC_SYSIN', 'PMIC_VDC_K')
r('200k', 'PMIC_VDC_K', 'PMIC_VDC')
r('200k', 'PMIC_VDC', 'GND')
c('1n 25V', 'PMIC_VDC')
c('1n', 'PWRON_L')                    # no key on the module; nogn has no power button [5B 1n]
r('100k', 'VCC_1V8_S3', 'PWRON_L')    # [E] idle high
r('100k', 'PMIC_SPI_CS', 'GND')
r('0', 'PMIC_PWRCTRL3', 'VSEL4')
r('0', 'PMIC_PWRCTRL2', 'VSEL5')
r('10k', 'VCC_1V8_S3', 'PMIC_INT_L')
r('10k', 'VCC_1V8_S3', 'PMIC_RESET_L')
c('100n', 'PMIC_RESET_L')
r('0', 'VCC_1V8_S3', 'VCC1V8_PMU_DDR_S3')
r('0', 'VCC_3V3_S3', 'VCC_3V3_PMU')
r('0', 'VCCA_1V8_S0', 'AVDD1V8_DDR_PLL_S0')

emit(';; ---- RK860 x3: BIG0 RK860-2, BIG1 RK860-3 on I2C0_M2, NPU RK860-2 on I2C1_M2 [RK1 / 5B]')
for name, val, vsel, scl, sda in (('BIG0', 'RK860-2', 'VSEL2', 'PMIC_I2C0_SCL', 'PMIC_I2C0_SDA'),
                                  ('BIG1', 'RK860-3', 'VSEL6', 'PMIC_I2C0_SCL', 'PMIC_I2C0_SDA'),
                                  ('NPU', 'RK860-2', 'VSEL3', 'PMIC_I2C1_SCL', 'PMIC_I2C1_SDA')):
    out_net = f'VDD_{"CPU_" if "BIG" in name else ""}{name}_S0'
    sw = f'{name}_LX'
    pins = {'A1': vsel, 'A2': 'BIG_NPU_EN', 'A3': scl, 'A4': out_net, 'B1': sda, 'B4': 'GND'}
    pins.update({b: 'GND' for b in ('B2', 'B3', 'C1', 'C2', 'C3', 'C4')})
    pins.update({b: 'VCC_SYSIN' for b in ('D1', 'D2', 'E1', 'E2')})
    pins.update({b: sw for b in ('D3', 'D4', 'E3', 'E4')})
    part(ref('U'), 'kore:RK860', val, 'kore:Rockchip_WLCSP-20_1.65x2.05mm_P0.4mm', sorted(pins.items()))
    decouple('VCC_SYSIN', '2x22u')
    l('0.24u', sw, out_net, 'Inductor_SMD:L_Taiyo-Yuden_MD-3030')
    decouple(out_net, '1u', *(['2x47u', '3x22u'] if name == 'NPU' else ['5x22u']))
    r('100R', out_net, 'GND')
r('100k', 'VCC_3V3_S3', 'BIG_NPU_EN')
r('120k', 'BIG_NPU_EN', 'GND')
soc('I2C0_SCL_M2', 'PMIC_I2C0_SCL')
soc('I2C0_SDA_M2', 'PMIC_I2C0_SDA')
soc('I2C1_SCL_M2', 'PMIC_I2C1_SCL')
soc('I2C1_SDA_M2', 'PMIC_I2C1_SDA')
for n in ('PMIC_I2C0_SCL', 'PMIC_I2C0_SDA', 'PMIC_I2C1_SCL', 'PMIC_I2C1_SDA'):
    r('2.2k', 'VCC_3V3_PMU', n)    # PMUIO2 = 3.3 V [5B]

emit(';; VCC_1V1_NLDO_S3 (SY8089) and switched VCC_3V3_S0 (SGM2576) [brain]')
part(ref('U'), 'kore:SY8089', 'SY8089AAC', 'Package_TO_SOT_SMD:SOT-23-5',
     [('4', 'VCC_SYSIN'), ('2', 'GND'), ('1', 'NLDO_EN'), ('3', 'NLDO_LX'), ('5', 'NLDO_FB')])
r('10k', 'PMIC_EXT_EN', 'NLDO_EN')
c('100n 25V', 'NLDO_EN')
c('10u', 'VCC_SYSIN')
l('2.2u', 'NLDO_LX', 'VCC_1V1_NLDO_S3', 'Inductor_SMD:L_1008_2520Metric')
r('100k', 'VCC_1V1_NLDO_S3', 'NLDO_FB')
r('120k', 'NLDO_FB', 'GND')
c('100p', 'VCC_1V1_NLDO_S3', 'NLDO_FB')
decouple('VCC_1V1_NLDO_S3', '22u', '100n')
part(ref('U'), 'kore:SGM2576', 'SGM2576', 'Package_TO_SOT_SMD:SOT-23-5',
     [('5', 'VCC_3V3_S3'), ('4', 'S0_3V3_EN'), ('1', 'VCC_3V3_S0'), ('2', 'GND'), ('3', 'SGM_OCB')])
r('10k', 'VCC_1V8_S0', 'S0_3V3_EN')
r('100k', 'S0_3V3_EN', 'GND')
r('4.7k', 'SGM_OCB', 'GND')
decouple('VCC_3V3_S3', '1u')
decouple('VCC_3V3_S0', '1u', '3x100n')

# ================================================================ RK3588 power map by ball name
emit()
emit(';; ---- RK3588 power map by ball name; I/O domains per [5B] except VCCIO5/6 at 1.8 V [kore]')
RAIL = [
    (r'^A?VSS(_\d+)?$|^TVSS(_d)?$|^PLL_AVSS$|^DDR_CH\d_PLL_AVSS$', 'GND'),
    (r'^VDD_CPU_BIG0_\d+$', 'VDD_CPU_BIG0_S0'), (r'^VDD_CPU_BIG0_MEM_\d+$', 'VDD_CPU_BIG0_MEM_S0'),
    (r'^VDD_CPU_BIG1_\d+$', 'VDD_CPU_BIG1_S0'), (r'^VDD_CPU_BIG1_MEM_\d+$', 'VDD_CPU_BIG1_MEM_S0'),
    (r'^VDD_CPU_LIT_\d+$', 'VDD_CPU_LIT_S0'), (r'^VDD_CPU_LIT_MEM_\d+$', 'VDD_CPU_LIT_MEM_S0'),
    (r'^VDD_GPU_\d+$', 'VDD_GPU_S0'), (r'^VDD_GPU_MEM_\d+$', 'VDD_GPU_MEM_S0'),
    (r'^VDD_NPU_\d+$', 'VDD_NPU_S0'), (r'^VDD_NPU_MEM_\d+$', 'VDD_NPU_MEM_S0'),
    (r'^VDD_VDENC_\d+$', 'VDD_VDENC_S0'), (r'^VDD_VDENC_MEM_\d+$', 'VDD_VDENC_MEM_S0'),
    (r'^VDD_LOGIC_\d+$', 'VDD_LOGIC_S0'),
    (r'^DDR_CH\d_VDDQ_\d+$|^DDR_CH\d_VDDQ_CK$', 'VDDQ_DDR_S0'),
    (r'^DDR_CH\d_VDDQ_CKE$', 'VDD2_DDR_S3'),      # [brain]; LPDDR5: confirm vs [5B+] (open)
    (r'^DDR_CH\d_VDD_\d+$|^DDR_CH\d_VDD_MIF_\d+$', 'VDD_DDR_S0'),
    (r'^DDR_CH\d_PLL_DVDD$', 'VDDA_DDR_PLL_S0'), (r'^DDR_CH\d_PLL_AVDD1V8$', 'AVDD1V8_DDR_PLL_S0'),
    (r'^PMUIO1_1V8$|^PMUIO2_1V8$', 'VCC1V8_PMU_DDR_S3'), (r'^PMUIO2$', 'VCC_3V3_PMU'),
    (r'^PMU_0V75$', 'VDD_0V75_S3'), (r'^OSC_1V8$|^PLL_AVDD1V8$', 'VCCA_1V8_S0'),
    (r'^PLL_DVDD0V75$|^OTP_VDDOTP_0V75$|^USB20_DVDD_0V75$|^HDMI/eDP_TX[01]_(A)?VDD_0V75$|^MIPI_CSI[01]_AVCC0V75$'
     r'|^MIPI_D/C_PHY\d_VDD$|^PCIE30_PORT[01]_AVDD0V75$|^HDMI_RX_AVDD0V75$', 'VDDA_0V75_S0'),
    (r'^EMMCIO_1V8$', 'VCC_1V8_S3'),
    (r'^VCCIO[1-6]_1V8$|^USB20_AVDD_1V8$', 'VCC_1V8_S0'),
    (r'^VCCIO2$', 'VCCIO_SD_S0'),
    (r'^VCCIO[3456]$', 'VCC_1V8_S0'),            # GPIO1/3/4 banks at 1.8 V: nogn's GPIOs, RGMII [kore]
    (r'^SARADC_AVDD_1V8$|^TYPEC[01]_DP[01]_VDDH_1V8$|^PCIE20_SATA30(_USB30)?_\d_AVDD_1V8$'
     r'|^HDMI/eDP_TX[01]_VDD_(IO|CMN)_1V8$|^MIPI_CSI[01]_AVCC1V8$|^MIPI_D/C_PHY\d_VDD_1V8$|^PCIE30_PORT[01]_AVDD1V8$',
     'VCCA_1V8_S0'),
    (r'^USB20_AVDD_3V3$|^HDMI_RX_(DVDD|VPH)3V3$', 'VCCA_3V3_S0'),
    (r'^TYPEC[01]_DP[01]_VDD(A)?_0V85$|^PCIE20_SATA30(_USB30)?_\d_AVDD_0V85$', 'VDDA_0V85_S0'),
    (r'^MIPI_D/C_PHY\d_VDD_1V2$', 'VDDA_1V2_S0'),
]
for b, name in SOC:
    for rx, net in RAIL:
        if re.match(rx, name):
            soc_net[b] = net
            soc_why[b] = 'power'
            break
for core in ('CPU_BIG0', 'CPU_BIG1', 'CPU_LIT', 'GPU', 'NPU', 'VDENC'):
    fb(f'VDD_{core}_S0', f'VDD_{core}_MEM_S0')
    c('22u', f'VDD_{core}_MEM_S0')
for net, vals in {'VDD_CPU_BIG0_S0': ['4x1u', '6x100n'], 'VDD_CPU_BIG1_S0': ['4x1u', '6x100n'],
                  'VDD_CPU_LIT_S0': ['4x1u', '5x100n'], 'VDD_GPU_S0': ['6x1u', '8x100n'], 'VDD_NPU_S0': ['4x1u', '6x100n'],
                  'VDD_LOGIC_S0': ['6x1u', '8x100n'], 'VDD_VDENC_S0': ['3x1u', '4x100n'],
                  'VDD_DDR_S0': ['2x10u', '2x1u', '4x100n'], 'VDDQ_DDR_S0': ['2x10u', '8x100n'],
                  'VDD2_DDR_S3': ['2x1u'], 'VDDA_DDR_PLL_S0': ['2x1u'], 'AVDD1V8_DDR_PLL_S0': ['2x1u'],
                  'VCC1V8_PMU_DDR_S3': ['2x100n'], 'VCC_3V3_PMU': ['100n'], 'VDD_0V75_S3': ['1u', '100n'],
                  'VCCA_1V8_S0': ['3x1u', '12x100n'], 'VDDA_0V75_S0': ['4x1u', '10x100n'],
                  'VDDA_0V85_S0': ['2x1u', '4x100n'], 'VDDA_1V2_S0': ['2x100n'], 'VCC_1V8_S0': ['10x100n'],
                  'VCC_1V8_S3': ['1u'], 'VCCIO_SD_S0': ['100n'], 'VCCA_3V3_S0': ['100n']}.items():
    decouple(net, *vals)

emit(';; clock, reset, PMIC control [brain/5B]')
soc('XIN_24M', 'XIN_24M')
soc('XOUT_24M', 'XOUT_24M')
part(ref('Y'), 'Device:Crystal_GND24', '24MHz 3225', 'Crystal:Crystal_SMD_3225-4Pin_3.2x2.5mm',
     [('1', 'XOUT_X1'), ('3', 'XIN_24M'), ('2', 'GND'), ('4', 'GND')])
r('22R', 'XOUT_24M', 'XOUT_X1')
r('510k', 'XOUT_24M', 'XIN_24M')
c('18p', 'XOUT_X1')
c('18p', 'XIN_24M')
soc('NPOR', 'PMIC_RESET_L')
soc('TSADC_SHUT', 'TSADC_SHUT')
r('0', 'TSADC_SHUT', 'PMIC_RESET_L')
soc('PMIC_SLEEP1', 'PMIC_SLEEP1')
for i in range(2, 7):
    soc(f'PMIC_SLEEP{i}', f'VSEL{i}')
soc('PMIC_INT_L', 'PMIC_INT_L')
soc('SPI2_CLK_M2', 'PMIC_SPI_CLK_SOC')
soc('SPI2_MOSI_M2', 'PMIC_SPI_MOSI_SOC')
soc('SPI2_CS0_M2', 'PMIC_SPI_CS')
r('22R', 'PMIC_SPI_CLK_SOC', 'PMIC_SPI_CLK')
r('22R', 'PMIC_SPI_MOSI_SOC', 'PMIC_SPI_MOSI')
for name, val in (('HDMI/eDP_TX0_REXT', '8.2k 1%'), ('TYPEC0_DP0_REXT', '8.2k 1%'), ('TYPEC0_USB20_OTG0_REXT', '200R 1%'),
                  ('USB20_HOST0_REXT', '200R 1%'), ('USB20_HOST1_REXT', '200R 1%'), ('TYPEC1_USB20_OTG1_REXT', '200R 1%'),
                  ('HDMI/eDP_TX1_REXT', '8.2k 1%'), ('TYPEC1_DP1_REXT', '8.2k 1%')):     # [5B]
    net = name.replace('/', '_')
    soc(name, net)
    r(val, net, 'GND')
for name in ('MIPI_D/C_PHY0_VREG', 'MIPI_D/C_PHY1_VREG'):
    net = name.replace('/', '')
    soc(name, net)
    c('1u', net)

# ---- debug UART2_M0 (RK3588 boot console, PMUIO2 3.3 V) to the edge, nogn J35 header [nogn e230793]
soc('UART2_TX_M0', 'DBG_UART_TX')
soc('UART2_RX_M0', 'DBG_UART_RX')
pin(236, 'DBG_UART_TX', 'UART2_TX_M0 boot console, 3.3 V')
pin(238, 'DBG_UART_RX', 'UART2_RX_M0 boot console, 3.3 V')
for n in ('DBG_UART_TX', 'DBG_UART_RX', 'GND', 'VCC_3V3_S0'):
    part(ref('TP'), 'Connector:TestPoint', n, 'TestPoint:TestPoint_Pad_D1.0mm', [('1', n)])

# ---- RTC: HYM8563TS on I2C6_M0, INT -> GPIO0_B0 [RK1 i2c6 rtc@51, 5B]. Backup from PMIC_BBAT (235)
# through a Schottky (charge-blocked, never driven) OR'd with VCC_3V3_S3 [nogn].
emit(';; ---- RTC HYM8563 + PMIC_BBAT (read-only, diode-blocked)')
soc('I2C6_SCL_M0', 'RTC_SCL')
soc('I2C6_SDA_M0', 'RTC_SDA')
soc('GPIO0_B0', 'RTC_INT_L')
r('2.2k', 'VCC_3V3_PMU', 'RTC_SCL')
r('2.2k', 'VCC_3V3_PMU', 'RTC_SDA')
r('47k', 'VCC1V8_PMU_DDR_S3', 'RTC_INT_L')     # [5B]; open-drain INT, 1.8 V PMUIO1
chip('U_RTC', 'hym8563', 'HYM8563', 'HYM8563TS', 'Package_SO:TSSOP-8_4.4x3mm_P0.65mm',
     {'OSCI': 'RTC_OSCI', 'OSCO': 'RTC_OSCO', 'INT': 'RTC_INT_L', 'VSS': 'GND', 'SDA': 'RTC_SDA', 'SCL': 'RTC_SCL',
      'CLKOUT': None, 'VDD': 'RTC_VDD'})
part(ref('Y'), 'Device:Crystal', '32.768kHz 3215', 'Crystal:Crystal_SMD_3215-2Pin_3.2x1.5mm',
     [('1', 'RTC_OSCI'), ('2', 'RTC_OSCO')])
c('10p', 'RTC_OSCI')
c('10p', 'RTC_OSCO')
part(ref('D'), 'Diode:BAT54C', 'BAT54C', 'Package_TO_SOT_SMD:SOT-23',
     [('1', 'PMIC_BBAT'), ('2', 'VCC_3V3_S3'), ('3', 'RTC_VDD')])     # common cathode: BBAT and 3V3 OR [E]
c('1u', 'RTC_VDD')
# RTC CLKOUT (open-drain) left NC, CLK32K_IN unused: as [5B]
pin(235, 'PMIC_BBAT', '3.0 V MCP1703 LDO on nogn; diode-blocked, never driven')

# ================================================================ eMMC 64 GB [brain]
emit(';; ---- eMMC 5.1 64 GB, HS400, 1.8 V I/O [brain]')
EMMC = [(r_['ball'], r_['name']) for r_ in csv.DictReader(open(os.path.join(HERE, 'lib/emmc_153_pins.csv')))]
em = {b: {'VCC': 'VCC_3V3_S3', 'VCCQ': 'VCC_1V8_S3', 'VSS': 'GND', 'VSSQ': 'GND', 'VDDi': 'EMMC_VDDI'}.get(n, 'EMMC_' + n)
      for b, n in EMMC}
part('U_EMMC', 'kore:eMMC_153', 'eMMC 5.1 64GB (Lexar/FORESEE FEMDNN064G-A3A55) [BOM]',
     'Package_BGA:LFBGA-153_11.5x13mm_Layout14x14_P0.5mm', sorted(em.items()))
c('1u', 'EMMC_VDDI')
decouple('VCC_3V3_S3', '2.2u', '100n')
decouple('VCC_1V8_S3', '2.2u', '100n')
for i in range(8):
    soc(f'EMMC_D{i}', f'EMMC_DAT{i}')
soc('EMMC_CMD', 'EMMC_CMD')
soc('EMMC_CLKOUT', 'EMMC_CLK_SOC')
r('0', 'EMMC_CLK_SOC', 'EMMC_CLK')
soc('EMMC_DATA_STROBE', 'EMMC_DS')
soc('EMMC_RSTN', 'EMMC_RST_n')
r('10k', 'VCC_1V8_S3', 'EMMC_CMD')

# ================================================================ LPDDR5
import kore_ddr                      # noqa: E402  (LPDDR5 section; needs soc(), part(), ...)
kore_ddr.build(globals())

# ================================================================ the SoC itself
part('U_SOC', 'kore:RK3588', 'RK3588', 'kore:Rockchip_FCBGA-1088_23x23mm_P0.65mm', sorted(soc_net.items()))

# ================================================================ the edge connector
NC = [p for p in range(1, 261) if p not in edge]
for p in NC:
    orin, nn = NOGN_PINS[p]
    assert nn == 'NC', (p, orin, nn)     # every pin nogn uses must be driven by kore
# module holes per the Jetson Orin Nano module drawing, DS-11105-001 v1.5 fig. 5-1/5-2 [S]: NPTH with annular GND pads.
# H1/H2 = 2x 2.75 mm on the edge opposite the fingers (carrier standoffs); H3-H6 = 4x 3.2 mm around the SoC (thermal plate).
for h in ('H1', 'H2'):
    part(h, 'Mechanical:MountingHole_Pad', 'M2.5 (2.75 NPTH)', 'MountingHole:MountingHole_2.7mm_M2.5_Pad', [('1', 'GND')])
for h in ('H3', 'H4', 'H5', 'H6'):
    part(h, 'Mechanical:MountingHole_Pad', '3.2 NPTH, plate', 'MountingHole:MountingHole_3.2mm_M3_Pad', [('1', 'GND')])
part('J_EDGE', 'kore:SODIMM260_EDGE', 'SO-DIMM 260 edge (Jetson/RK1 map)', 'kore:SODIMM-260_Edge',
     [(str(p), edge[p][0]) for p in sorted(edge)])

# ================================================================ outputs
open(os.path.join(HERE, 'kore.loon'), 'w').write('\n'.join(out) + '\n')
ball_of_net = defaultdict(list)
for b, n in soc_net.items():
    ball_of_net[n].append(b)
with open(os.path.join(HERE, 'pinmap.csv'), 'w', newline='') as f:
    w = csv.writer(f)
    w.writerow(['sodimm_pin', 'jetson_name', 'nogn_net', 'kore_net', 'rk3588_ball', 'rk3588_function', 'rk3588_ball_name',
                'gpio', 'note'])
    for p in range(1, 261):
        orin, nn = NOGN_PINS[p]
        net, note = edge.get(p, ('NC', ''))
        # the SoC ball behind this edge net (direct, or through a series part's _SOC / _1V8 twin)
        balls = []
        for cand in (net, net + '_SOC', net + '_1V8', {'FORCE_REC': 'SARADC_IN0_BOOT'}.get(net, '')):
            balls += ball_of_net.get(cand, [])
        if net.endswith('_BUF') or net in ('GND', 'VDD_IN'):
            balls = []
        bs = sorted(set(balls))
        w.writerow([p, orin, nn, net, ' '.join(bs) if len(bs) <= 2 else f'{len(bs)} balls',
                    ' '.join(soc_why[b] for b in bs) if len(bs) <= 2 else '',
                    ' '.join(dict(SOC)[b] for b in bs) if len(bs) <= 2 else '',
                    ' '.join(gpio_of(b) for b in bs) if len(bs) <= 2 else '', note])

unused = [b for b, _ in SOC if b not in soc_net]
with open(os.path.join(HERE, 'soc_unused.txt'), 'w') as f:
    f.write('# RK3588 balls kore leaves unconnected (generated)\n')
    for b in unused:
        f.write(f'{b}\t{dict(SOC)[b]}\n')
print(f'kore.loon: {sum(1 for s in out if s.startswith("[part"))} parts; SoC {len(soc_net)}/1088 balls used, '
      f'{len(unused)} NC; edge {len(edge)}/260 pins driven, {len(NC)} NC')
