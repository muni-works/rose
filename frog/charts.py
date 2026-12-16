"""frog charts: quadruped price vs payload pareto map (kinepedia) and the line's price / cost / margin.
Kinepedia: ~/Developer/actuator.wiki/data/robots/<vendor>/<robot>.yaml (every record that says quadruped, with a
USD price and a payload). Price = the lowest USD list price in the record; payload = the first payload_kg claim.
frog points are MODELLED (frog/out/sizing.json: trot payload at x1.25 rotating-rated) and PROPOSED prices.
  uv run -q --with matplotlib --with pyyaml python frog/charts.py  -> frog/renders/frog-pareto.png, frog-margin.png"""
import glob
import json
import os
import matplotlib
matplotlib.use('Agg')
import matplotlib.pyplot as plt   # noqa: E402
import yaml                       # noqa: E402

HERE = os.path.dirname(os.path.abspath(__file__))
KP = os.path.expanduser('~/Developer/actuator.wiki/data/robots')
INK, INK2, GRID = '#191919', '#666666', '#e6e6e6'
BLUE, ORANGE, AQUA = '#257de0', '#f47230', '#00b894'


def kinepedia():
    out = []
    for f in sorted(glob.glob(f'{KP}/*/*.yaml')):
        t = open(f).read()
        if 'quadruped' not in t.lower():
            continue
        d = yaml.safe_load(t)
        usd = [p['amount'] for p in d.get('prices') or [] if p.get('currency') == 'USD' and p.get('amount')]
        sp = d.get('specs', d)
        pl = sp.get('payload_kg') or []
        ms = sp.get('mass_kg') or []
        if not usd or not pl:
            continue
        out.append(dict(name=d.get('name') or os.path.basename(f)[:-5], price=min(usd), payload=pl[0]['value'],
                        mass=ms[0]['value'] if ms else None, file=os.path.relpath(f, KP)))
    return out


def style(ax):
    for s in ('top', 'right'):
        ax.spines[s].set_visible(False)
    for s in ('left', 'bottom'):
        ax.spines[s].set_color(GRID)
    ax.tick_params(colors=INK2, labelsize=9)
    ax.grid(True, color=GRID, lw=0.8)
    ax.set_axisbelow(True)


def pareto(kp, sz, bom):
    fig, ax = plt.subplots(figsize=(9, 5.6), dpi=150)
    style(ax)
    pts = sorted(kp, key=lambda r: r['price'])
    front, best = [], -1
    for r in pts:
        if r['payload'] > best:
            front.append(r)
            best = r['payload']
    ax.step([r['price'] for r in front], [r['payload'] for r in front], where='post', color=INK2, lw=1.2, ls='--', zorder=1)
    ax.scatter([r['price'] for r in kp], [r['payload'] for r in kp], s=70, color=BLUE, edgecolor='white', lw=2, zorder=3, label='on sale (kinepedia, claimed)')
    for r in kp:
        ax.annotate(r['name'], (r['price'], r['payload']), xytext=(6, 4), textcoords='offset points', fontsize=8.5, color=INK)
    fx = [bom[v]['price'] for v in ('mini', 'pro', 'max')]
    fy = [sz[v]['payload_trot'] for v in ('mini', 'pro', 'max')]
    ax.scatter(fx, fy, s=90, marker='D', color=ORANGE, edgecolor='white', lw=2, zorder=4, label='frog (modelled payload, proposed price)')
    for v, x, y in zip(('mini', 'pro', 'max'), fx, fy):
        ax.annotate(f'frog {v}', (x, y), xytext=(6, -12), textcoords='offset points', fontsize=9, color=INK, weight='bold')
    ax.set_xscale('log')
    ax.set_xlabel('price, USD (log)', color=INK2)
    ax.set_ylabel('payload, kg', color=INK2)
    ax.set_title('quadrupeds: price vs payload  (dashed = cheapest-for-payload frontier, on-sale robots)', color=INK, fontsize=11, loc='left')
    ax.legend(frameon=False, fontsize=9, loc='upper left')
    fig.tight_layout()
    fig.savefig(os.path.join(HERE, 'renders', 'frog-pareto.png'))


def margin(bom):
    fig, ax = plt.subplots(figsize=(9, 4.6), dpi=150)
    style(ax)
    vs = ['mini', 'pro', 'max']
    for i, v in enumerate(vs):
        b = bom[v]
        p, fees = b['price'], b['price'] * 0.06
        segs = [(b['motors'], BLUE, 'motors (landed)'), (b['cost_q1'] - b['motors'], AQUA, 'rest of BOM + labour (q1)'),
                (fees, '#f2a600', 'fees 3 % + warranty 3 %'), (p - fees - b['cost_q1'], ORANGE, 'margin at q1')]
        x0 = 0
        for w, c, lab in segs:
            ax.barh(i, w, left=x0, color=c, height=0.55, edgecolor='white', lw=2, label=lab if i == 0 else None)
            x0 += w
        ax.annotate(f"${p:,}  ·  {b['margin_q1']:.0%} q1 / {b['margin_q10']:.0%} q10", (p, i), xytext=(8, 0),
                    textcoords='offset points', va='center', fontsize=9, color=INK)
    ax.set_yticks(range(3), [f'frog {v}' for v in vs])
    ax.invert_yaxis()
    ax.set_xlim(0, 17500)
    ax.set_xlabel('USD per unit (proposed list price; 100 % deposit)', color=INK2)
    ax.set_title('frog line: where the price goes', color=INK, fontsize=11, loc='left')
    ax.legend(frameon=False, fontsize=8.5, ncol=4, loc='lower center', bbox_to_anchor=(0.5, -0.42))
    fig.tight_layout()
    fig.savefig(os.path.join(HERE, 'renders', 'frog-margin.png'))


if __name__ == '__main__':
    kp = kinepedia()
    sz = json.load(open(os.path.join(HERE, 'out', 'sizing.json')))
    bom = json.load(open(os.path.join(HERE, 'out', 'bom.json')))
    os.makedirs(os.path.join(HERE, 'renders'), exist_ok=True)
    pareto(kp, sz, bom)
    margin(bom)
    for r in kp:
        print(f"{r['name']:24s} ${r['price']:>8,.0f}  {r['payload']:>5} kg  {r['file']}")
