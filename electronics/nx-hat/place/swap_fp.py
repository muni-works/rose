"""Swap footprints on a routed board for a library footprint with the same pads (courtyard / silk changes),
keeping position, side, orientation, reference, value, attributes and pad nets.
   <KiCad python> place/swap_fp.py board.kicad_pcb lib.pretty NAME REF ..."""
import os, sys
import pcbnew
B, lib, name = sys.argv[1:4]; b = pcbnew.LoadBoard(B)
FP = {f.GetReference(): f for f in b.GetFootprints()}
for ref in sys.argv[4:]:
    old = FP[ref]; new = pcbnew.FootprintLoad(lib, name)
    new.SetReference(ref); new.SetValue(old.GetValue()); new.SetFPID(pcbnew.LIB_ID('nxhat', name))
    new.SetPath(old.GetPath()); new.SetAttributes(old.GetAttributes()); new.SetDNP(old.IsDNP())
    nets = {p.GetNumber() + '@%d,%d' % (p.GetFPRelativePosition().x, p.GetFPRelativePosition().y): p.GetNet() for p in old.Pads()}
    bynum = {p.GetNumber(): p.GetNet() for p in old.Pads() if p.GetNumber() != 'MP'}
    b.Add(new)
    if old.IsFlipped():
        new.Flip(new.GetPosition(), pcbnew.FLIP_DIRECTION_TOP_BOTTOM)
    new.SetOrientation(old.GetOrientation()); new.SetPosition(old.GetPosition())
    miss = 0
    for p in new.Pads():
        k = p.GetNumber() + '@%d,%d' % (p.GetFPRelativePosition().x, p.GetFPRelativePosition().y)
        if k in nets: p.SetNet(nets[k])
        elif os.environ.get('BYNUM') and p.GetNumber() in bynum: p.SetNet(bynum[p.GetNumber()])
        else: miss += 1
    b.Remove(old); print(ref, 'swapped, unmatched pads', miss)
b.Save(B)
