"""Pick U10 (STM32H723VGT6, LQFP-100) pins for the plain-GPIO nets so each sits on the MCU side
facing what it connects to. It rewrites the U10 pin map in nerv.loon (schematic and board stay
in step through build.sh), so it runs before routing, not on a routed board (v0.2's pin_swap.py
edits a board only).

    <KiCad python> place/gpio_swap.py <any board with the current placement> [--write]

Only nets with no alternate function are moved: enables, standbys, chip selects, interrupts,
status inputs, LEDs. ADC, timer, UART/SPI/I2C/CAN/ETH/USB/SWD, oscillator and boot pins stay.
Free pins taken are plain GPIOs (PC14/PC15/PC13 are left out: low drive).
Firmware note: an EXTI input must not share its pin number with another EXTI input.
"""
import re, sys, math, itertools
import pcbnew
SWAP = ['ESTOP1', 'ESTOP2', 'MCU_EN', 'WD_KICK', 'WD_OK', 'PHY_RST', 'CANA_STBY', 'CANB_STBY', 'CANU_STBY',
        'LED_STAT', 'BK1_PG', 'IMU_INT', 'CANX_INT', 'CANX_CS', 'IMU_CS', 'SERVO_DIR', 'SERVO_EN', 'HAT_PRES',
        'PACK_S3', 'USB_V1OK', 'PD_IRQ', 'HS_FLT_I', 'HS_FLT_T', 'INA_ALERT']
# LQFP-100 pins that are plain GPIO on the H723 and unused by any fixed function in this design
FREE_OK = {1, 2, 3, 4, 5, 36, 37, 38, 39, 40, 41, 42, 43, 45, 58, 62, 64, 65, 66, 67, 68, 69, 77, 78, 79, 80, 83, 84, 85, 86, 87, 90, 93, 97, 98}
LOON = __file__.rsplit('/place/', 1)[0] + '/nerv.loon'

b = pcbnew.LoadBoard(sys.argv[1]); mm = pcbnew.ToMM
u = b.FindFootprintByReference('U10')
pin_xy = {int(p.GetNumber()): (mm(p.GetX()), mm(p.GetY())) for p in u.Pads() if p.GetNumber().isdigit()}
src = open(LOON).read()
i = src.index('[part "U10"'); j = src.index(']]', i)
pairs = re.findall(r'"([0-9]+)" "([^"]+)"', src[i:j])
cur = {n: int(p) for p, n in pairs if n in SWAP}
used = {int(p) for p, n in pairs}
slots = sorted((set(cur.values()) - {7, 8, 9}) | (FREE_OK - used))   # PC13-15: low drive, vacated
# partner centroid: every other pad on the net
cent = {}
for net in cur:
    pts = [(mm(p.GetX()), mm(p.GetY())) for f in b.GetFootprints() if f.GetReference() != 'U10' for p in f.Pads() if p.GetNetname() == net]
    cent[net] = (sum(x for x, _ in pts) / len(pts), sum(y for _, y in pts) / len(pts)) if pts else pin_xy[cur[net]]
d = lambda net, s: math.dist(pin_xy[s], cent[net])
asg = dict(cur)
before = sum(d(n, s) for n, s in asg.items())
improved = True
while improved:                                    # pairwise exchange / move-to-free until stable
    improved = False
    for a in list(asg):
        for s in slots:
            other = next((n for n, t in asg.items() if t == s), None)
            old = d(a, asg[a]) + (d(other, s) if other else 0)
            new = d(a, s) + (d(other, asg[a]) if other else 0)
            if new < old - 0.05:
                if other: asg[other] = asg[a]
                asg[a] = s; improved = True
after = sum(d(n, s) for n, s in asg.items())
moves = {n: (cur[n], s) for n, s in asg.items() if s != cur[n]}
print('GPIO air-wire to partners: %.0f mm -> %.0f mm, %d nets moved' % (before, after, len(moves)))
for n, (a, s) in sorted(moves.items()):
    print('  %-10s pin %3d -> %3d' % (n, a, s))
if '--write' in sys.argv:
    seg = src[i:j]
    for n, (a, s) in moves.items():
        seg = re.sub(r'"%d" "%s"' % (a, re.escape(n)), '"@%d" "%s"' % (s, n), seg)
    seg = seg.replace('"@', '"')
    open(LOON, 'w').write(src[:i] + seg + src[j:])
