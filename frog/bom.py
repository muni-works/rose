"""frog costed BOM at q1 and q10, and margin at candidate prices, by the lymb line's method
(side-session note lymb-line-spec.md section 1 and 9): motors at US landed retail, net of 3 % payment fees
and a 3 % warranty reserve, labour at $50/h. Nothing here is a quote; tags say where each figure came from:
  [kp]    kinepedia list price, ~/Developer/actuator.wiki/data/actuators/robstride/<m>.yaml (retrieved 2026-11-29..12-15)
  [lymb]  lymb-line-spec.md section 9 (Cam's shop notes, 2026-12-16), same method
  [est]   my estimate, no quote
    python3 frog/bom.py  -> prints the tables, writes frog/BOM.csv
"""
import csv
import os

HERE = os.path.dirname(os.path.abspath(__file__))
FEES = 0.06
LABOUR = 50.0

# item, qty, unit q1, unit q10, source, note
ROWS = [
    ('RobStride RS06 (hip pitch + knee)', 8, 235, 235, '[est] landed; list $210 [kp] rs06.yaml', 'lymb method: landed retail at q1 and q10; RS06 landed not in lymb notes'),
    ('RobStride RS02 (ab/ad)', 4, 190, 190, '[lymb] landed; list $145 [kp] rs02.yaml', ''),
    ('5052 3.2 mm plates: thighs, shins, yokes (bent), walls, decks, neck', 1, 450, 270, '[est] scaled from lymb plates 300/180 [lymb] by plate mass 3.4 kg vs arm', 'needs a SendCutSend quote'),
    ('printed skins (PETG 0.74 kg) + TPU paws', 1, 90, 60, '[est]', 'frog.py volumes'),
    ('fasteners, clevis pins, sleeves, washers, Loctite', 1, 80, 55, '[est] from lymb 70/45 [lymb]', ''),
    ('nerv limb controller (one per leg pair)', 2, 180, 110, '[est] prototype PCBA; retail target $249 (nerv-ecosystem.md)', 'unquoted'),
    ('battery 12S1P Molicel P50B 216 Wh, BQ76952 BMS, case, dock', 1, 240, 190, '[est] rose body pack halved (body/fab/BOM.csv: NOT PRICED there)', ''),
    ('charger 50.4 V 3 A', 1, 60, 45, '[est]', ''),
    ('cortex head (Orin NX 16 GB, A603, face, cameras, audio, own 50 Wh pack, shell)', 1, 1150, 1000, '[est] body/fab/BOM.csv cortex rows are NOT PRICED', 'biggest unknown after motors'),
    ('IMU (BMI088 class) in the body', 1, 25, 20, '[est]', ''),
    ('e-stop button + ELRS wireless e-stop (rx + handheld)', 1, 105, 85, '[est] lymb e-stop 60/35 [lymb] + ELRS', ''),
    ('harness: XT60/XT30, CAN, 14-18 AWG high-flex', 1, 90, 60, '[est] from lymb 85/60 [lymb]', ''),
    ('packaging / crate', 1, 60, 40, '[est] from lymb 40/30 [lymb]', ''),
]
HOURS = (20.0, 10.0)        # [est] build + bring-up per unit: ~2.5x lymb's 8 / 4 h


def totals(rows, hours):
    q1 = sum(q * a for _, q, a, _, _, _ in rows) + hours[0] * LABOUR
    q10 = sum(q * b for _, q, _, b, _, _ in rows) + hours[1] * LABOUR
    return q1, q10


def margin(price, cost):
    return (price * (1 - FEES) - cost) / price


def main():
    with open(os.path.join(HERE, 'BOM.csv'), 'w', newline='') as f:
        w = csv.writer(f)
        w.writerow(['item', 'qty', 'unit q1 USD', 'unit q10 USD', 'ext q1', 'ext q10', 'source', 'note'])
        for n, q, a, b, s, note in ROWS:
            w.writerow([n, q, a, b, q * a, q * b, s, note])
        w.writerow(['labour at $50/h', f'{HOURS[0]:.0f} h / {HOURS[1]:.0f} h', '', '', HOURS[0] * LABOUR, HOURS[1] * LABOUR, '[est]', ''])
    for n, q, a, b, s, _ in ROWS:
        print(f'{n[:62]:62s} {q:2d} x {a:5d} / {b:5d}  = {q * a:6d} / {q * b:6d}  {s}')
    full = totals(ROWS, HOURS)
    head = [r for r in ROWS if not r[0].startswith('cortex')]
    hl = totals(head, (HOURS[0] - 2, HOURS[1] - 1))
    motors = sum(q * a for n, q, a, _, _, _ in ROWS if n.startswith('RobStride'))
    print(f'\nfrog with cortex  cost q1 ${full[0]:,.0f}  q10 ${full[1]:,.0f}   (motors ${motors:,} = {motors / full[0]:.0%} of q1)')
    print(f'frog headless     cost q1 ${hl[0]:,.0f}  q10 ${hl[1]:,.0f}')
    for p in (5999, 6999, 7999, 8999):
        print(f'  ${p:,}: with cortex {margin(p, full[0]):+.0%} / {margin(p, full[1]):+.0%}   headless {margin(p, hl[0]):+.0%} / {margin(p, hl[1]):+.0%}   (q1 / q10)')


if __name__ == '__main__':
    main()
