"""Remove stacked duplicate vias (same net, centres within 50 um).   dupvia.py board"""
import sys, pcbnew
b = pcbnew.LoadBoard(sys.argv[1]); kept = []; rm = []
for t in b.GetTracks():
    if t.Type() == pcbnew.PCB_VIA_T:
        p, n = t.GetPosition(), t.GetNetname()
        if any(n == m and abs(p.x - q.x) < 50000 and abs(p.y - q.y) < 50000 for m, q in kept): rm.append(t)
        else: kept.append((n, p))
for t in rm: b.Remove(t)
b.Save(sys.argv[1]); print('removed', len(rm))
