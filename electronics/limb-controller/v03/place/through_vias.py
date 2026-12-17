"""Make every via a through via (F.Cu-B.Cu). vcad a5205cb writes blind (In1-B, F-In2) and micro
(F-In1, In2-B) vias for plane drops even without --blind-vias; a standard 4L fab builds through
vias only. DRC afterwards shows any that now clash on the layers they newly cross.
    <KiCad python> place/through_vias.py <board.kicad_pcb>"""
import sys, pcbnew
b = pcbnew.LoadBoard(sys.argv[1]); n = 0
for v in b.GetTracks():
    if v.GetClass() == 'PCB_VIA' and v.GetViaType() != pcbnew.VIATYPE_THROUGH:
        v.SetViaType(pcbnew.VIATYPE_THROUGH); v.SetLayerPair(pcbnew.F_Cu, pcbnew.B_Cu); n += 1
pcbnew.ZONE_FILLER(b).Fill(b.Zones()); b.Save(sys.argv[1]); print('through vias made', n)
