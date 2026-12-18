"""Stand-in 3D bodies for nerv's own footprints (KiCad ships none for these): coloured VRML boxes sized from each
footprint's courtyard, heights from the makers' drawings (approximate; for renders, not the shell CAD).
Patches the (model ...) line into nerv.pretty after lib/gen_lib.py.   python3 lib/gen_3d.py"""
import os, re
HERE = os.path.dirname(os.path.abspath(__file__)); NERV = os.path.dirname(HERE)
KI3D = '${KICAD9_3DMODEL_DIR}'
#           footprint: (height mm, rgb, inset mm from the courtyard) or a stock KiCad model
BODY = {
    'AMASS_XT30PW22_M': (8.4, (0.95, 0.72, 0.10), 0.5),        # Amass yellow nylon
    'AMASS_XT90PW22_M': (15.4, (0.95, 0.72, 0.10), 0.5),
    'Bel_0826-1X1T-HS-F': (13.6, (0.78, 0.78, 0.80), 0.4),     # MagJack, tin shield
    'Fuse_Littelfuse_456_40A': (4.0, (0.92, 0.90, 0.85), 0.6),  # Nano2 ceramic
    'ELRS_RP1_PADS': (3.2, (0.15, 0.35, 0.75), 0.3),           # ELRS RX module (placeholder)
}
EASYEDA = {   # LCSC/EasyEDA meshes (downloaded with Cam's OK 2026-12-17), pin-aligned by lib/obj2wrl.py
    'AMASS_XT30PW22_M': 'XT30PW22_M',            # C19268030
    'AMASS_XT90PW22_M': ('XT90PW22_M', '--rot', '180', '--fit'),   # C3040694: its pins disagree with our land (STATUS), so face it by hand: power pins on ours
    'Bel_0826-1X1T-HS-F': 'Bel_0826-1X1T-HT-F',  # C3179450, HT-F sibling of our HS-F, same body
}
STOCK = {'TI_DGX0019A_VSSOP-19': KI3D + '/Package_SO.3dshapes/TSSOP-20_4.4x5mm_P0.5mm.wrl'}

def crtyd(t):
    xs, ys = [], []
    for m in re.finditer(r'\((fp_line|fp_rect|fp_poly)(.*?)\(layer "F\.CrtYd"\)', t, re.S):
        for x, y in re.findall(r'\((?:start|end|xy) ([-\d.]+) ([-\d.]+)\)', m.group(2)):
            xs.append(float(x)); ys.append(float(y))
    return min(xs), min(ys), max(xs), max(ys)

def wrl(path, b, h, rgb):
    u = 1 / 2.54                                   # VRML units in KiCad: 0.1 in
    x0, y0, x1, y1 = b
    pts = [(x, -y, z) for z in (0, h) for (x, y) in ((x0, y0), (x1, y0), (x1, y1), (x0, y1))]
    faces = '0,1,2,3,-1,4,7,6,5,-1,0,4,5,1,-1,1,5,6,2,-1,2,6,7,3,-1,3,7,4,0,-1'
    open(path, 'w').write('#VRML V2.0 utf8\nShape { appearance Appearance { material Material { diffuseColor %g %g %g specularColor 0.3 0.3 0.3 shininess 0.4 } }\n'
        ' geometry IndexedFaceSet { coord Coordinate { point [ %s ] } coordIndex [ %s ] } }\n'
        % (*rgb, ', '.join('%.4f %.4f %.4f' % (x * u, y * u, z * u) for x, y, z in pts), faces))

for f in sorted(os.listdir(os.path.join(NERV, 'nerv.pretty'))):
    name = f[:-10]; p = os.path.join(NERV, 'nerv.pretty', f)
    if name not in BODY and name not in STOCK: continue
    t = open(p).read(); t = re.sub(r'\s*\(model .*?\n\s*\)\s*\)\s*\)', '', t, flags=re.S)
    if name in EASYEDA:
        e = EASYEDA[name] if isinstance(EASYEDA[name], tuple) else (EASYEDA[name],)
        src = os.path.join(NERV, 'nerv.3dshapes', 'easyeda', e[0] + '.obj')
        import subprocess, sys
        subprocess.run([sys.executable, '-I', os.path.join(HERE, 'obj2wrl.py'), src, p, os.path.join(NERV, 'nerv.3dshapes', name + '_easyeda.wrl'), *e[1:]], check=True)
        t = open(p).read(); t = re.sub(r'\s*\(model .*?\n\s*\)\s*\)\s*\)', '', t, flags=re.S)
        t = re.sub(r'\n  \(model .*\)\n', '\n', t)
        model = '${KIPRJMOD}/../nerv.3dshapes/' + name + '_easyeda.wrl'
    elif name in BODY:
        h, rgb, ins = BODY[name]; b = crtyd(t); b = (b[0] + ins, b[1] + ins, b[2] - ins, b[3] - ins)
        wrl(os.path.join(NERV, 'nerv.3dshapes', name + '.wrl'), b, h, rgb)
        model = '${KIPRJMOD}/../nerv.3dshapes/' + name + '.wrl'     # the board lives in place/
    else:
        model = STOCK[name]
    t = t.rstrip()[:-1].rstrip() + '\n  (model "%s" (offset (xyz 0 0 0)) (scale (xyz 1 1 1)) (rotate (xyz 0 0 0)))\n)\n' % model
    open(p, 'w').write(t); print('model:', name)
