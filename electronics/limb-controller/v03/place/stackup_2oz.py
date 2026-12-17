"""Write a 4-layer, 1.6 mm stackup with 2 oz (0.070 mm) outer copper into a routed board.
vcad writes no (stackup) block, which KiCad reads as 1 oz everywhere. Inner layers stay 1 oz.
Dielectrics: generic JLC/PCBWay-style 4L 1.6 mm (prepreg 0.21, core 1.065); thicknesses are
nominal, not a quoted fab stackup. Run before DRC / DFM / hc_strip.
    python3 place/stackup_2oz.py <in.kicad_pcb> [out.kicad_pcb]"""
import re, sys
src = sys.argv[1]; dst = sys.argv[2] if len(sys.argv) > 2 else src
t = open(src).read()
STACK = '''(stackup
      (layer "F.SilkS" (type "Top Silk Screen"))
      (layer "F.Paste" (type "Top Solder Paste"))
      (layer "F.Mask" (type "Top Solder Mask") (thickness 0.01))
      (layer "F.Cu" (type "copper") (thickness 0.07))
      (layer "dielectric 1" (type "prepreg") (thickness 0.21) (material "FR4") (epsilon_r 4.4) (loss_tangent 0.02))
      (layer "In1.Cu" (type "copper") (thickness 0.035))
      (layer "dielectric 2" (type "core") (thickness 1.03) (material "FR4") (epsilon_r 4.5) (loss_tangent 0.02))
      (layer "In2.Cu" (type "copper") (thickness 0.035))
      (layer "dielectric 3" (type "prepreg") (thickness 0.21) (material "FR4") (epsilon_r 4.4) (loss_tangent 0.02))
      (layer "B.Cu" (type "copper") (thickness 0.07))
      (layer "B.Mask" (type "Bottom Solder Mask") (thickness 0.01))
      (layer "B.Paste" (type "Bottom Solder Paste"))
      (layer "B.SilkS" (type "Bottom Silk Screen"))
      (copper_finish "ENIG")
      (dielectric_constraints no))
'''
t = re.sub(r'\(stackup\b.*?\(dielectric_constraints \w+\)\s*\)\s*', '', t, flags=re.S)   # replace any existing
m = re.search(r'\(setup\s*', t)
assert m, 'no (setup) block'
t = t[:m.end()] + STACK + '    ' + t[m.end():]
open(dst, 'w').write(t)
print('stackup: 4L 1.6 mm, F/B 0.070 mm (2 oz), In1/In2 0.035 mm')
