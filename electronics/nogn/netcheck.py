"""Check the exported schematic against the loon circuit: every pin on the net loon put it on,
and no two loon nets merged. Usage: python3 netcheck.py nx_hat.loon nx_hat.kicad_sch
Also fails on single-pin nets (a typo leaves a pin alone) and lists every unwired IC pin
to nc_pins.txt for review (vcad puts a no-connect on any pin the loon does not name)."""
import collections, re, subprocess, sys, tempfile, xml.etree.ElementTree as ET

KICAD_CLI = '/Applications/KiCad/KiCad.app/Contents/MacOS/kicad-cli'
loon, sch = sys.argv[1], sys.argv[2]
src = open(loon).read()
want = {}
q = r'"([^"]*)"'
for m in re.findall(r'\[(?:r|c) %s %s %s %s\]' % (q, q, q, q), src):
    want[(m[0], '1')], want[(m[0], '2')] = m[2], m[3]
for ref, a, b in [(m[0], m[2], m[3]) for m in re.findall(r'\[cfp %s %s \S+ %s %s\]' % (q, q, q, q), src)]:
    want[(ref, '1')], want[(ref, '2')] = a, b
for ref, net in re.findall(r'\[flag %s %s\]' % (q, q), src):
    want[(ref, '1')] = net
for ref, body in re.findall(r'\[part %s [^\n]*?\s*#\[([^\]]*)\]\]' % q, src):
    toks = re.findall(q, body)
    for pin, net in zip(toks[::2], toks[1::2]):
        want[(ref, pin)] = net
with tempfile.NamedTemporaryFile(suffix='.xml') as t:
    subprocess.run([KICAD_CLI, 'sch', 'export', 'netlist', '--format', 'kicadxml', '-o', t.name, sch],
                   check=True, capture_output=True)
    got = {(n.get('ref'), n.get('pin')): net.get('name')
           for net in ET.parse(t.name).getroot().iter('net') for n in net.iter('node')}
groups = collections.defaultdict(set)
for k, n in want.items():
    groups[got.get(k)].add(n)
merged = {g: v for g, v in groups.items() if len(v) > 1}
missing = [k for k in want if k not in got]
print('%d pins, %d loon nets -> %d KiCad nets' % (len(want), len(set(want.values())), len(set(got.values()))))
for g, v in merged.items():
    print('MERGED in KiCad:', sorted(v))
if missing:
    print('pins missing in KiCad:', missing)
single = collections.Counter(want.values())
lonely = sorted(n for n, k in single.items() if k == 1)
for n in lonely:
    print('SINGLE-PIN net:', n)
# every pin KiCad knows but the loon left unnamed
root = None
with tempfile.NamedTemporaryFile(suffix='.xml') as t:
    subprocess.run([KICAD_CLI, 'sch', 'export', 'netlist', '--format', 'kicadxml', '-o', t.name, sch], check=True, capture_output=True)
    root = ET.parse(t.name).getroot()
nc = sorted((n.get('ref'), n.get('pin'), n.get('pinfunction') or '') for net in root.iter('net') for n in net.iter('node')
            if (n.get('ref'), n.get('pin')) not in want and not n.get('ref').startswith('#'))
with open('nc_pins.txt', 'w') as f:
    f.write('# pins with no loon connection (no-connect in the schematic). Review each.\n')
    for ref, pin, fn in nc:
        f.write(f'{ref}\t{pin}\t{fn}\n')
print('%d unwired pins -> nc_pins.txt' % len(nc))
sys.exit(1 if merged or missing or lonely else 0)
