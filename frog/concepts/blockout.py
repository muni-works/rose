"""frog ID concepts: Blender blockouts at pro proportions (thigh = shin 200 mm, back ~420 mm), one pose,
camera and light for all, so they compare. Not CAD: form studies to work backward from.
run: /Applications/Blender.app/Contents/MacOS/Blender -b -P frog/concepts/blockout.py -- <outdir>"""
import bpy, math, sys
from mathutils import Vector

OUT = sys.argv[sys.argv.index('--') + 1]
ORANGE, WARM_WHITE, SATIN_BLACK, GRAPHITE = (1.0, 0.26, 0.04), (0.86, 0.84, 0.79), (0.025, 0.025, 0.028), (0.08, 0.085, 0.09)

ALU, ALU_DARK = (0.80, 0.80, 0.82), (0.16, 0.165, 0.17)
CONCEPTS = {
    # round 3: hip actuators enveloped by shoulder pods that grow from the body; shin tapers to the paw
    'r5-white': dict(shell=WARM_WHITE, joint=WARM_WHITE, ring=ORANGE),
    'r5-black': dict(shell=SATIN_BLACK, joint=SATIN_BLACK, ring=ORANGE),
}


def mat(name, rgb, rough=0.45, metal=0.0, emit=None):
    m = bpy.data.materials.new(name); m.use_nodes = True
    b = next(n for n in m.node_tree.nodes if n.type == 'BSDF_PRINCIPLED')
    b.inputs['Base Color'].default_value = (*rgb, 1); b.inputs['Roughness'].default_value = rough
    b.inputs['Metallic'].default_value = metal
    if emit:
        b.inputs['Emission Color'].default_value = (*emit, 1); b.inputs['Emission Strength'].default_value = 4.0
    return m


def put(o, m, bevel=None, sub=0):
    o.data.materials.append(m)
    if bevel:
        bv = o.modifiers.new('b', 'BEVEL'); bv.width = bevel; bv.segments = 6; bv.limit_method = 'NONE'
    if sub:
        s = o.modifiers.new('s', 'SUBSURF'); s.levels = s.render_levels = sub
    bpy.ops.object.shade_smooth()
    return o


def box(c, d, m, bevel):
    bpy.ops.mesh.primitive_cube_add(location=c); o = bpy.context.object; o.scale = (d[0] / 2, d[1] / 2, d[2] / 2)
    bpy.ops.object.transform_apply(scale=True)
    return put(o, m, bevel)


def blob(c, r, m, rot=(0, 0, 0)):
    bpy.ops.mesh.primitive_uv_sphere_add(segments=48, ring_count=24, location=c); o = bpy.context.object
    o.scale = r; o.rotation_euler = rot
    return put(o, m)


def rod(p, q, r, m):
    p, q = Vector(p), Vector(q); d = q - p
    bpy.ops.mesh.primitive_cylinder_add(vertices=40, radius=r, depth=d.length, location=(p + q) / 2)
    o = bpy.context.object; o.rotation_euler = d.to_track_quat('Z', 'Y').to_euler()
    return put(o, m, bevel=r * 0.5)


def disc(c, r, w, m, axis='y'):
    bpy.ops.mesh.primitive_cylinder_add(vertices=64, radius=r, depth=w, location=c)
    o = bpy.context.object
    if axis == 'y':
        o.rotation_euler = (math.pi / 2, 0, 0)
    return put(o, m, bevel=min(r, w) * 0.3)


def frog(cfg):
    bpy.ops.wm.read_factory_settings(use_empty=True)
    sc = bpy.context.scene
    shell = mat('shell', cfg['shell'], 0.5)

    dark = mat('dark', SATIN_BLACK, 0.6)
    acc = mat('acc', cfg['ring'], 0.4)
    glass = mat('glass', (0.01, 0.01, 0.012), 0.05)
    lens = mat('lens', (0.02, 0.05, 0.08), 0.1, emit=(0.3, 0.6, 1.0))
    joint = mat('joint', cfg['joint'], 0.45)
    zb, L = 0.38, 0.20
    hx, hy = 0.235, 0.165
    BW, BH = 0.25, 0.14                                              # body holds the ab/ad motors at its corners (axis x)
    yab = BW / 2 - 0.05
    top = box((0.02, 0, zb + 0.02), (0.68, BW, BH), shell, 0.05)
    box((0.35, 0, zb + 0.045), (0.06, 0.16, 0.05), glass, 0.024)
    for ys in (1, -1):
        blob((0.382, ys * 0.04, zb + 0.047), (0.006, 0.011, 0.011), lens)
    box((0.02, 0, zb - 0.052), (0.56, BW - 0.05, 0.01), dark, 0.004)
    for xs in (1, -1):
        for ys in (1, -1):
            # ab/ad: flush cap on the body end face, coaxial seam ring (gap constant as it turns)
            ex = 0.36 if xs > 0 else -0.32
            for r, w, m_ in ((0.047, 0.004, dark), (0.043, 0.005, shell)):
                bpy.ops.mesh.primitive_cylinder_add(vertices=64, radius=r, depth=w, location=(ex + xs * w / 2, ys * yab, zb))
                c = bpy.context.object; c.rotation_euler = (0, math.pi / 2, 0); put(c, m_, bevel=0.0015)
            # leg module: everything outboard swings about the ab/ad axis
            piv = Vector((xs * hx, ys * yab, zb))
            bpy.ops.object.empty_add(location=piv); E = bpy.context.object
            E.rotation_euler = (ys * math.radians(15 if (xs < 0 and ys > 0) else 0), 0, 0)
            before = set(bpy.data.objects)
            hip = Vector((xs * hx, ys * (BW / 2 + 0.042), zb))
            foot = Vector((xs * hx - 0.02, hip.y, 0.025 + (0 if (xs > 0 or ys < 0) else 0.0)))
            d = (hip - foot).length
            a = math.acos(min(1, d / (2 * L)))
            u = (foot - hip).normalized()
            ang = math.atan2(u.z, u.x) - a
            knee = hip + Vector((math.cos(ang) * L, 0, math.sin(ang) * L))
            # hip+knee motor drum: flattened, soft edge (30 % radius), seam gap 3 mm off the body side
            disc(hip, 0.064, 0.074, shell)
            disc(hip + Vector((0, ys * 0.0372, 0)), 0.048, 0.003, dark)
            disc(hip + Vector((0, ys * 0.0386, 0)), 0.044, 0.003, shell)
            disc(hip + Vector((0, ys * 0.0402, 0)), 0.011, 0.001, acc)
            # thigh grows out of the drum: teardrop, drum-diameter at the hip, tapering to the knee
            n = (knee - hip).normalized()
            for f, rz in ((0.18, 0.058), (0.45, 0.044), (0.72, 0.032)):
                blob(hip + (knee - hip) * f, (0.07, 0.03, rz), shell, rot=(0, -math.atan2(n.z, n.x), 0))
            blob(knee, (0.026, 0.028, 0.026), shell)
            sh = (foot - knee); m2 = knee + sh / 2
            bpy.ops.mesh.primitive_cone_add(vertices=48, radius1=0.010, radius2=0.019, depth=sh.length, location=m2)
            c = bpy.context.object; c.rotation_euler = (knee - foot).to_track_quat('Z', 'Y').to_euler(); c.scale = (1.0, 0.8, 1.0)
            put(c, shell, bevel=0.006)
            blob(foot, (0.024, 0.02, 0.022), dark)
            for o in set(bpy.data.objects) - before:
                mw = o.matrix_world.copy(); o.parent = E; o.matrix_parent_inverse = E.matrix_world.inverted()
    bpy.ops.mesh.primitive_plane_add(size=20); g = bpy.context.object
    g.data.materials.append(mat('floor', (0.82, 0.81, 0.79), 0.8))
    for loc, e, s in (((2, -2, 2.5), 260, 2.5), ((-2.5, -1, 1.5), 70, 3.0), ((-1, 3, 2), 180, 1.5)):
        bpy.ops.object.light_add(type='AREA', location=loc); l = bpy.context.object
        l.data.energy, l.data.size = e, s
        l.rotation_euler = (Vector((0, 0, 0.3)) - Vector(loc)).to_track_quat('-Z', 'Y').to_euler()
    w = bpy.data.worlds.new('w'); sc.world = w; w.use_nodes = True
    w.node_tree.nodes['Background'].inputs['Color'].default_value = (0.8, 0.8, 0.8, 1)
    w.node_tree.nodes['Background'].inputs['Strength'].default_value = 0.12
    bpy.ops.object.camera_add(); cam = bpy.context.object; sc.camera = cam
    cam.data.lens = 70
    sc.render.engine = 'CYCLES'; sc.cycles.samples = 96; sc.cycles.use_denoising = True
    sc.render.resolution_x, sc.render.resolution_y = 1400, 900
    sc.view_settings.view_transform = 'AgX'
    return sc, cam


VIEWS = {'34': (-35, 15, 2.4), 'side': (-90, 4, 2.6), 'rear34': (-150, 14, 2.4)}
for name, cfg in CONCEPTS.items():
    sc, cam = frog(cfg)
    for vn, (az, el, dist) in VIEWS.items():
        t = Vector((0, 0, 0.26))
        a, e = math.radians(az), math.radians(el)
        cam.location = t + dist * Vector((math.cos(e) * math.cos(a), math.cos(e) * math.sin(a), math.sin(e)))
        cam.rotation_euler = (t - cam.location).to_track_quat('-Z', 'Y').to_euler()
        sc.render.filepath = f'{OUT}/{name}-{vn}.png'
        bpy.ops.render.render(write_still=True)
