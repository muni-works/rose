"""Give no-net pads the schematic's unconnected-(...) net names (what KiCad's Update PCB from Schematic does),
so the parity check matches.   <KiCad python> place/fix_parity.py board.kicad_pcb nx_hat.kicad_sch"""
import pcbnew, subprocess, sys, tempfile, xml.etree.ElementTree as ET
b = pcbnew.LoadBoard(sys.argv[1])
with tempfile.NamedTemporaryFile(suffix='.xml') as f:
    subprocess.run(['/Applications/KiCad/KiCad.app/Contents/MacOS/kicad-cli', 'sch', 'export', 'netlist', '--format', 'kicadxml', '-o', f.name, sys.argv[2]], check=True, capture_output=True)
    root = ET.parse(f.name).getroot()
want = {}
for net in root.iter('net'):
    if net.get('name').startswith('unconnected-'):
        for n in net.iter('node'):
            want[(n.get('ref'), n.get('pin'))] = net.get('name').replace('/', '{slash}')
fixed = 0
for fp in b.GetFootprints():
    for p in fp.Pads():
        nm = want.get((fp.GetReference(), p.GetNumber()))
        if nm and p.GetNetname() != nm:
            ni = b.FindNet(nm)
            if ni is None:
                ni = pcbnew.NETINFO_ITEM(b, nm); b.Add(ni)
            p.SetNet(ni); fixed += 1
b.Save(sys.argv[1]); print(fixed)
