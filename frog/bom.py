"""frog line costed BOM (mini / pro / max) at q1 and q10, and margin at candidate prices, by the lymb line's method
(side-session note lymb-line-spec.md sections 1 and 9): motors at US landed retail, net of 3 % payment fees and a
3 % warranty reserve, labour at $50/h. paid 100 % up front once priced (Cam, 2026-12-16), so no financing cost.
Nothing here is a quote; tags say where each figure came from:
  [kp]    kinepedia list price, ~/Developer/actuator.wiki/data/actuators/robstride/<m>.yaml (retrieved 2026-11-29..12-15)
  [lymb]  lymb-line-spec.md section 9 (Cam's shop notes, 2026-12-16), same method
  [est]   my estimate, no quote
    python3 frog/bom.py   (after frog/sizing.py)  -> prints, writes frog/BOM.csv and frog/out/bom.json
"""
import csv
import json
import os

HERE = os.path.dirname(os.path.abspath(__file__))
FEES, LABOUR = 0.06, 50.0
LANDED = {'RS02': 190, 'RS06': 235, 'RS03': 251, 'RS04': 275}        # [lymb]; RS06 [est] (list $210 [kp])
PRICES = {'mini': 6999, 'pro': 8999, 'max': 12999}                     # proposed list (Cam decides)
HEADLESS_OFF = 1500                                                    # proposed headless discount


def rows(v, sz):
    s = sz[v]
    ab, hip, knee = s['motors']
    plate_kg = s['mass']['struct']
    k = plate_kg / 4.2                                    # v1 plates 4.2 kg -> $450 / $270 [est]
    big = v == 'max'
    out = []
    mot = {}
    for m in (ab, hip, knee):
        mot[m] = mot.get(m, 0) + 4
    for m, q in mot.items():
        out.append((f'RobStride {m}', q, LANDED[m], LANDED[m], f'[lymb]/[est] landed; list ${ {"RS02": 145, "RS06": 210, "RS03": 225, "RS04": 255}[m]} [kp]'))
    out += [
        ('5052 plates (thighs, shins, yokes, walls, decks, neck)', 1, round(450 * k), round(270 * k), f'[est] scaled by structure mass {plate_kg:.1f} kg; needs a SendCutSend quote'),
        ('printed skin, leg covers, caps (PETG) + TPU paws', 1, 140 if big else 90, 95 if big else 60, '[est]'),
        ('fasteners, shoulder-bolt pins + axles, 8 rod ends, knee bushings, angle brackets, PEM standoffs', 1, 240 if big else 180, 170 if big else 130, '[est] frog/fab/<v>/mechanical.csv; lymb fasteners 70/45 [lymb] + linkage hardware'),
        ('nerv spinal-cord board (one, provisional; Orin is on the nogn head)', 1, 180, 110, '[est] prototype PCBA; retail target $249 (nerv-ecosystem.md)'),
        (('hart max 12S2P 432 Wh brick' if big else 'hart pro 12S1P 216 Wh brick'), 1, 400 if big else 275, 329 if big else 225,
         '[est] rose battery/BOM.csv: ~$329 / ~$225 at q100 incl. UN38.3; q1 marked up [est]'),
        ('charger 50.4 V', 1, 90 if big else 60, 65 if big else 45, '[est]'),
        ('cortex head (Orin NX 16 GB, cameras, face, audio, shell)', 1, 1150, 1000, '[est] body/fab/BOM.csv cortex rows NOT PRICED'),
        ('IMU', 1, 25, 20, '[est]'),
        ('ELRS wireless e-stop (stop latch is on nerv)', 1, 45, 35, '[est] ELRS remote + receiver'),
        ('harness', 1, 120 if big else 90, 85 if big else 60, '[est] from lymb 85/60 [lymb]'),
        ('packaging / crate', 1, 110 if big else 60, 80 if big else 40, '[est]'),
    ]
    return out


HOURS = {'mini': (18.0, 9.0), 'pro': (20.0, 10.0), 'max': (26.0, 13.0)}   # [est] build + bring-up


def cost(rs, h, headless=False):
    rs = [r for r in rs if not (headless and r[0].startswith('cortex'))]
    dh = 2.0 if headless else 0.0
    return (sum(q * a for _, q, a, _, _ in rs) + (h[0] - dh) * LABOUR,
            sum(q * b for _, q, _, b, _ in rs) + (h[1] - dh / 2) * LABOUR)


def margin(price, c):
    return (price * (1 - FEES) - c) / price


def main():
    sz = json.load(open(os.path.join(HERE, 'out', 'sizing.json')))
    res = {}
    with open(os.path.join(HERE, 'BOM.csv'), 'w', newline='') as f:
        w = csv.writer(f)
        w.writerow(['variant', 'item', 'qty', 'unit q1 USD', 'unit q10 USD', 'ext q1', 'ext q10', 'source'])
        for v in ('mini', 'pro', 'max'):
            rs = rows(v, sz)
            for n, q, a, b, src in rs:
                w.writerow([v, n, q, a, b, q * a, q * b, src])
            h = HOURS[v]
            w.writerow([v, 'labour at $50/h', f'{h[0]:.0f} h / {h[1]:.0f} h', '', '', h[0] * LABOUR, h[1] * LABOUR, '[est]'])
            full, hl = cost(rs, h), cost(rs, h, True)
            mot = sum(q * a for n, q, a, _, _ in rs if n.startswith('RobStride'))
            p, ph = PRICES[v], PRICES[v] - HEADLESS_OFF
            res[v] = dict(cost_q1=full[0], cost_q10=full[1], headless_q1=hl[0], headless_q10=hl[1], motors=mot,
                          price=p, price_headless=ph, margin_q1=margin(p, full[0]), margin_q10=margin(p, full[1]),
                          margin_headless_q1=margin(ph, hl[0]), margin_headless_q10=margin(ph, hl[1]))
            print(f"\nfrog {v}: cost q1 ${full[0]:,.0f} / q10 ${full[1]:,.0f}  (motors ${mot:,} = {mot / full[0]:.0%});  headless ${hl[0]:,.0f} / ${hl[1]:,.0f}")
            for pp in (p - 2000, p - 1000, p, p + 1000, p + 2000):
                print(f"  ${pp:,}: {margin(pp, full[0]):+.0%} / {margin(pp, full[1]):+.0%}   headless ${pp - HEADLESS_OFF:,}: {margin(pp - HEADLESS_OFF, hl[0]):+.0%} / {margin(pp - HEADLESS_OFF, hl[1]):+.0%}")
    json.dump(res, open(os.path.join(HERE, 'out', 'bom.json'), 'w'), indent=1)


if __name__ == '__main__':
    main()
