"""High-current strip test (review/hc_strip.py, adapted to v0.3 nets): delete every track
narrower than 0.70 mm on the 48 V nets and GND, refill zones, save; then run KiCad DRC and
count unconnected items. Any open means the 48 V path depends on thin copper (S3).
    <KiCad python> place/hc_strip.py <in.kicad_pcb> strip <out.kicad_pcb>"""
import pcbnew, sys
b = pcbnew.LoadBoard(sys.argv[1]); mm = pcbnew.ToMM
hc = ['VIN_IN', 'VIN', 'VIN_S', 'VBUS', 'BRK_R', 'PC_S']
if sys.argv[2] == 'strip':
    rm = [t for t in b.GetTracks() if t.GetClass() == "PCB_TRACK" and t.GetNetname() in hc + ['GND'] and mm(t.GetWidth()) < 0.70]
    for t in rm:
        b.Remove(t)
    print("removed", len(rm))
pcbnew.ZONE_FILLER(b).Fill(b.Zones())
b.BuildConnectivity()
pcbnew.SaveBoard(sys.argv[3], b)
