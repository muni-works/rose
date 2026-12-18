"""Mark DNP on the exported schematic for a stuffing variant. Refs between ';; @head-only' and ';; @end'
in the loon are DNP on the nerv variant; refs between ';; @nerv-only' and ';; @end' are DNP on the head
variant. Usage: python3 stuff.py nx_hat.loon nx_hat.kicad_sch head|nerv [pro|max|mini]. Module tier: refs between
';; @display' and ';; @end' (the HDMI block) are DNP on mini (Turing RK1: DP only). Writes variants.csv too."""
import re, sys
loon, sch, variant = sys.argv[1:4]
tier = sys.argv[4] if len(sys.argv) > 4 else 'pro'
blocks = {'head': set(), 'nerv': set(), 'display': set()}
cur = None
for line in open(loon):
    m = re.match(r'\s*;; @(head|nerv)-only|\s*;; @(display)', line)
    if m: cur = m.group(1) or m.group(2); continue
    if re.match(r'\s*;; @end', line): cur = None; continue
    if cur:
        for ref in re.findall(r'\[(?:part|r|c|cfp|flag) "([A-Z]+[0-9]+)"', line):
            blocks[cur].add(ref)
dnp = set(blocks['nerv'] if variant == 'head' else blocks['head'])
if tier == 'mini':
    dnp |= blocks['display']
s = open(sch).read()
def mark(m):
    blk = m.group(0)
    ref = re.search(r'\(property "Reference" "([^"]+)"', blk)
    if ref and ref.group(1) in dnp:
        blk = blk.replace('(on_board yes)', '(on_board yes)\n\t\t(dnp yes)', 1)
    return blk
s = re.sub(r'\t\(symbol\n\t\t\(lib_id .*?\n\t\)\n', mark, s, flags=re.S)
open(sch, 'w').write(s)
with open('variants.csv', 'w') as f:
    f.write('ref,head,nerv,mini\n')
    for r in sorted(blocks['head']): f.write(f'{r},fit,DNP,\n')
    for r in sorted(blocks['nerv']): f.write(f'{r},DNP,fit,\n')
    for r in sorted(blocks['display']): f.write(f'{r},fit,fit,DNP\n')
print(f'{variant}/{tier}: {len(dnp)} DNP ({sum(1 for _ in re.finditer(r"dnp yes", s))} marked)')
