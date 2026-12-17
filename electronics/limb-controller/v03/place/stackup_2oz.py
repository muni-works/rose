"""Write a 4- or 6-layer (by the board's layers), 1.6 mm stackup with OZ (env, default 1) oz outer copper: 1 oz chosen for CircuitHub, since 2 oz needs >=6 mil and the board has 0.15 mm traces into a routed board.
vcad writes no (stackup) block, which KiCad reads as 1 oz everywhere. Inner layers stay 1 oz.
Dielectrics: generic JLC/PCBWay-style 4L 1.6 mm (prepreg 0.21, core 1.065); thicknesses are
nominal, not a quoted fab stackup. Run before DRC / DFM / hc_strip.
    python3 place/stackup_2oz.py <in.kicad_pcb> [out.kicad_pcb]"""
import re, sys
src = sys.argv[1]; dst = sys.argv[2] if len(sys.argv) > 2 else src
t = open(src).read()
L4 = '''(stackup
      (layer "F.SilkS" (type "Top Silk Screen"))
      (layer "F.Paste" (type "Top Solder Paste"))
      (layer "F.Mask" (type "Top Solder Mask") (thickness 0.01))
      (layer "F.Cu" (type "copper") (thickness OUTCU))
      (layer "dielectric 1" (type "prepreg") (thickness 0.21) (material "FR4") (epsilon_r 4.4) (loss_tangent 0.02))
      (layer "In1.Cu" (type "copper") (thickness 0.035))
      (layer "dielectric 2" (type "core") (thickness 1.03) (material "FR4") (epsilon_r 4.5) (loss_tangent 0.02))
      (layer "In2.Cu" (type "copper") (thickness 0.035))
      (layer "dielectric 3" (type "prepreg") (thickness 0.21) (material "FR4") (epsilon_r 4.4) (loss_tangent 0.02))
      (layer "B.Cu" (type "copper") (thickness OUTCU))
'''
L6 = '''(stackup
      (layer "F.SilkS" (type "Top Silk Screen"))
      (layer "F.Paste" (type "Top Solder Paste"))
      (layer "F.Mask" (type "Top Solder Mask") (thickness 0.01))
      (layer "F.Cu" (type "copper") (thickness OUTCU))
      (layer "dielectric 1" (type "prepreg") (thickness 0.1) (material "FR4") (epsilon_r 4.4) (loss_tangent 0.02))
      (layer "In1.Cu" (type "copper") (thickness 0.035))
      (layer "dielectric 2" (type "core") (thickness 0.45) (material "FR4") (epsilon_r 4.5) (loss_tangent 0.02))
      (layer "In2.Cu" (type "copper") (thickness 0.035))
      (layer "dielectric 3" (type "prepreg") (thickness 0.2) (material "FR4") (epsilon_r 4.4) (loss_tangent 0.02))
      (layer "In3.Cu" (type "copper") (thickness 0.035))
      (layer "dielectric 4" (type "core") (thickness 0.45) (material "FR4") (epsilon_r 4.5) (loss_tangent 0.02))
      (layer "In4.Cu" (type "copper") (thickness 0.035))
      (layer "dielectric 5" (type "prepreg") (thickness 0.1) (material "FR4") (epsilon_r 4.4) (loss_tangent 0.02))
      (layer "B.Cu" (type "copper") (thickness OUTCU))
'''
TAIL = '''      (layer "B.Mask" (type "Bottom Solder Mask") (thickness 0.01))
      (layer "B.Paste" (type "Bottom Solder Paste"))
      (layer "B.SilkS" (type "Bottom Silk Screen"))
      (copper_finish "ENIG")
      (dielectric_constraints no))
'''
OUT = '%.3f' % (0.035 * float(__import__('os').environ.get('OZ', '1')))
STACK = (L6 if '"In4.Cu"' in t else L4) + TAIL
STACK = STACK.replace("OUTCU", OUT)
t = re.sub(r'\(stackup\b.*?\(dielectric_constraints \w+\)\s*\)\s*', '', t, flags=re.S)   # replace any existing
m = re.search(r'\(setup\s*', t)
assert m, 'no (setup) block'
t = t[:m.end()] + STACK + '    ' + t[m.end():]
open(dst, 'w').write(t)
print('stackup: %dL 1.6 mm nominal, F/B %s mm, inner 0.035 mm' % ((6 if '"In4.Cu"' in t else 4), OUT))
