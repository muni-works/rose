"""Move footprints of a routed board to their nx_hat.loon placement and strip the copper that touched their old
pads (the closers re-lay it).  move_parts.py board.kicad_pcb REF ...   (KiCad's Python)"""
import math, os, re, sys
import pcbnew
mm, to_mm = pcbnew.FromMM, pcbnew.ToMM
B = sys.argv[1]; refs = sys.argv[2:]
loon = open(os.path.join(os.path.dirname(os.path.abspath(__file__)), '..', 'nx_hat.loon')).read()
board = pcbnew.LoadBoard(B)
FP = {f.GetReference(): f for f in board.GetFootprints()}
doomed = []
for ref in refs:
    m = re.search(r'\[(EcadPlace|EcadPlaceBack) "%s" ([-\d.]+) ([-\d.]+) ([-\d.]+)\]' % ref, loon)
    fp = FP[ref]
    old = [(to_mm(p.GetPosition().x), to_mm(p.GetPosition().y), p.GetNetname()) for p in fp.Pads()]
    gone = 0
    for t in list(board.GetTracks()):
        a = (to_mm(t.GetStart().x), to_mm(t.GetStart().y)); b = (to_mm(t.GetEnd().x), to_mm(t.GetEnd().y))
        if any(t.GetNetname() == n and min(math.dist(a, (x, y)), math.dist(b, (x, y))) < 1.2 for x, y, n in old):
            doomed.append(t); gone += 1
    back = m.group(1) == 'EcadPlaceBack'
    if fp.IsFlipped() != back:
        fp.Flip(fp.GetPosition(), pcbnew.FLIP_DIRECTION_LEFT_RIGHT if hasattr(pcbnew, 'FLIP_DIRECTION_LEFT_RIGHT') else False)
    fp.SetPosition(pcbnew.VECTOR2I(mm(float(m.group(2))), mm(float(m.group(3)))))
    fp.SetOrientationDegrees((-float(m.group(4))) % 360)
    print(ref, 'moved, stripped', gone)
for t in {id(t): t for t in doomed}.values():
    board.Remove(t)
board.Save(B)
