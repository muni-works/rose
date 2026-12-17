"""Delete the tracks / vias named in shorting, clearance and hole-clearance violations (the copper, never pads).
Re-opening a connection is fine: the closers lay it again. drop_shorts.py board.kicad_pcb drc.json (KiCad's Python)"""
import json, sys
import pcbnew
r = json.load(open(sys.argv[2])); board = pcbnew.LoadBoard(sys.argv[1])
bad = set()
for v in r.get('violations', []):
    if v.get('type') in ('shorting_items', 'clearance', 'hole_clearance', 'tracks_crossing'):
        for it in v.get('items', []):
            if it.get('description', '').startswith(('Track', 'Via', 'Arc')):
                bad.add(it['uuid'])
gone = [t for t in list(board.GetTracks()) if t.m_Uuid.AsString() in bad]
for t in gone:
    board.Remove(t)
board.Save(sys.argv[1]); print(len(gone))
