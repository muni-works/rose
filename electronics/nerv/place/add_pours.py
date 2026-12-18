# Add the power zones vcad dropped, then fill every zone. usage: add_pours.py board.kicad_pcb
import sys, pcbnew
b = pcbnew.LoadBoard(sys.argv[1]); mm = pcbnew.FromMM
have = {(z.GetNetname(), z.GetLayerName()) for z in b.Zones()}
W, H = 120, 75
POURS = [('VPSE54', 'In3.Cu', (66.0, 0.6, 119.4, 23.5), 2), ('GND', 'B.Cu', (0.4, 0.4, W-0.4, H-0.4), 0),
         ('GND', 'F.Cu', (0.4, 0.4, W-0.4, H-0.4), 0)]
# In4 is all +3V3 (3V3 loads are spread over the whole board; GND keeps full planes on In1 and B)
for z in list(b.Zones()):
    if z.GetLayerName() == 'In4.Cu' and not z.GetIsRuleArea():
        b.Remove(z)
have = {(z.GetNetname(), z.GetLayerName()) for z in b.Zones()}
POURS.append(('+3V3', 'In4.Cu', (0.4, 0.4, W-0.4, H-0.4), 1))
for net, layer, (x0, y0, x1, y1), pri in POURS:
    if (net, layer) in have: continue
    z = pcbnew.ZONE(b); z.SetLayer(b.GetLayerID(layer)); z.SetNet(b.FindNet(net)); z.SetAssignedPriority(pri)
    z.SetLocalClearance(mm(0.3)); z.SetMinThickness(mm(0.2)); z.SetThermalReliefGap(mm(0.3)); z.SetThermalReliefSpokeWidth(mm(0.4))
    o = z.Outline(); o.NewOutline()
    for x, y in ((x0, y0), (x1, y0), (x1, y1), (x0, y1)): o.Append(mm(x), mm(y))
    b.Add(z); print('added', net, layer)
for z in b.Zones():
    if z.GetNetname() in ('VBUS48', 'VPSE54', '+3V3'): z.SetPadConnection(pcbnew.ZONE_CONNECTION_FULL)
pcbnew.ZONE_FILLER(b).Fill(b.Zones()); b.Save(sys.argv[1]); print('filled', len(list(b.Zones())))
