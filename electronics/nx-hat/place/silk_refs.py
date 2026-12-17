"""Move every footprint's reference designator from silkscreen to the fab layer (the assembly drawing carries it).
At 0.5 mm pitch and 0402 density the silk refs overlap pads and each other.  <KiCad python> silk_refs.py board.kicad_pcb"""
import sys
import pcbnew
b = pcbnew.LoadBoard(sys.argv[1]); n = 0
for fp in b.GetFootprints():
    r = fp.Reference()
    if r.GetLayer() in (pcbnew.F_SilkS, pcbnew.B_SilkS):
        r.SetLayer(pcbnew.B_Fab if r.GetLayer() == pcbnew.B_SilkS else pcbnew.F_Fab); n += 1
b.Save(sys.argv[1]); print(n)
