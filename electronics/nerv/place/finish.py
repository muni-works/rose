"""Stamp the nerv finish into an exported board: matte black mask, white silk, ENIG, 8 layers (1.6 mm: 8 x 35 um Cu + 7 x 0.19 mm FR4).
    python3 place/finish.py place/nerv_placed.kicad_pcb   (vcad export does not write a stackup)"""
import re, sys
p = sys.argv[1]; s = open(p).read()
def L(name, typ, extra=''): return '      (layer "%s" (type "%s")%s)\n' % (name, typ, extra)
cu = lambda n: L(n, 'copper', ' (thickness 0.035)')
die = lambda i, t: '      (layer "dielectric %d" (type "%s") (thickness %s) (material "FR4") (epsilon_r 4.5) (loss_tangent 0.02))\n' % (i, t, '0.19')
st = ('    (stackup\n' + L('F.SilkS', 'Top Silk Screen', ' (color "White")') + L('F.Paste', 'Top Solder Paste') +
      L('F.Mask', 'Top Solder Mask', ' (color "Black") (thickness 0.01)') + cu('F.Cu') + die(1, 'prepreg') + cu('In1.Cu') + die(2, 'core') +
      cu('In2.Cu') + die(3, 'prepreg') + cu('In3.Cu') + die(4, 'core') + cu('In4.Cu') + die(5, 'prepreg') + cu('In5.Cu') + die(6, 'core') + cu('In6.Cu') + die(7, 'prepreg') + cu('B.Cu') +
      L('B.Mask', 'Bottom Solder Mask', ' (color "Black") (thickness 0.01)') + L('B.Paste', 'Bottom Solder Paste') +
      L('B.SilkS', 'Bottom Silk Screen', ' (color "White")') +
      '      (copper_finish "ENIG")\n      (dielectric_constraints no)\n    )\n')
s = re.sub(r'    \(stackup\n.*?\n    \)\n', '', s, flags=re.S)
s = s.replace('(setup\n', '(setup\n' + st, 1)
# references off the silk (assembly drawing keeps them on Fab): the white silk carries only the port legends
s = re.sub(r'(\(property "Reference" "(?!ART_)[^"]*"\s*\(at [^)]*\)\s*(?:\(unlocked yes\)\s*)?\(layer ")([FB])\.SilkS"', r'\1\2.Fab"', s)
open(p, 'w').write(s); print('finish stamped:', p)
