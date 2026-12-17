"""Copy the schematic's DNP and exclude-from-BOM flags onto the board's footprints (the parity check compares them).
DNP footprints are also left out of the position file.   <KiCad python> place/sync_attrs.py board.kicad_pcb nx_hat.kicad_sch"""
import re, sys
import pcbnew
s = open(sys.argv[2]).read()
attrs = {}
for blk in re.findall(r'\n\t\(symbol\n\t\t\(lib_id .*?\n\t\)', s, flags=re.S):
    ref = re.search(r'\(property "Reference" "([^"]+)"', blk)
    if ref:
        attrs[ref.group(1)] = ('(dnp yes)' in blk, '(in_bom no)' in blk)
b = pcbnew.LoadBoard(sys.argv[1]); n = 0
for fp in b.GetFootprints():
    a = attrs.get(fp.GetReference())
    if not a:
        continue
    dnp, nobom = a
    if fp.IsDNP() != dnp or fp.IsExcludedFromBOM() != nobom:
        fp.SetDNP(dnp); fp.SetExcludedFromBOM(nobom); fp.SetExcludedFromPosFiles(dnp); n += 1
b.Save(sys.argv[1]); print(n)
