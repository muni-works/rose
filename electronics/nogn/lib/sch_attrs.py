"""Post-export schematic attributes vcad does not write: PWR_FLAG symbols (PF*) are not on the board or the BOM,
mounting holes (H*) are on the board but not in the BOM (matches their footprints). Fixes the parity check's
missing_footprint and footprint_symbol_mismatch items.   python3 lib/sch_attrs.py nx_hat.kicad_sch"""
import re, sys
p = sys.argv[1]; s = open(p).read()
def fix(m):
    blk = m.group(0); ref = re.search(r'\(property "Reference" "([^"]+)"', blk)
    ref = ref.group(1) if ref else ''
    if re.fullmatch(r'PF\d+', ref):
        blk = blk.replace('(in_bom yes)', '(in_bom no)', 1).replace('(on_board yes)', '(on_board no)', 1)
    elif re.fullmatch(r'H\d+', ref):
        blk = blk.replace('(in_bom yes)', '(in_bom no)', 1)
    return blk
s2 = re.sub(r'\n\t\(symbol\n\t\t\(lib_id .*?\n\t\)', fix, s, flags=re.S)
open(p, 'w').write(s2); print('ok')
