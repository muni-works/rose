"""frog ID concepts: Blender blockouts at pro proportions (thigh = shin 200 mm, back ~420 mm), one pose,
camera and light for all, so they compare. Not CAD: form studies to work backward from.
run: /Applications/Blender.app/Contents/MacOS/Blender -b -P frog/concepts/blockout.py -- <outdir>"""
import bpy, math, sys
from mathutils import Vector

OUT = sys.argv[sys.argv.index('--') + 1]
ORANGE, WARM_WHITE, SATIN_BLACK, GRAPHITE = (1.0, 0.26, 0.04), (0.86, 0.84, 0.79), (0.025, 0.025, 0.028), (0.08, 0.085, 0.09)

ALU, ALU_DARK = (0.80, 0.80, 0.82), (0.16, 0.165, 0.17)
CONCEPTS = {
    # A+C: one seamless shell on honest machined legs. Varies one axis at a time: shell colour, then leg anodize.
    'ac-white-alu':   dict(shell=WARM_WHITE, leg=ALU, ring=ORANGE),
    'ac-black-alu':   dict(shell=SATIN_BLACK, leg=ALU, ring=ORANGE),
    'ac-white-gun':   dict(shell=WARM_WHITE, leg=ALU_DARK, ring=ORANGE),
    'ac-black-gun':   dict(shell=SATIN_BLACK, leg=ALU_DARK, ring=ORANGE),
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
    metal = mat('metal', cfg['leg'], 0.32, 1.0)                 # bead-blast / anodized 6061
    dark = mat('dark', SATIN_BLACK, 0.6)
    acc = mat('acc', cfg['ring'], 0.4)
    glass = mat('glass', (0.01, 0.01, 0.012), 0.05)
    lens = mat('lens', (0.02, 0.05, 0.08), 0.1, emit=(0.3, 0.6, 1.0))
    zb, L = 0.38, 0.20
    hx, hy = 0.235, 0.19
    # A: one soft body, the hips' inner halves tuck into it
    top = box((0, 0, zb + 0.045), (0.60, 0.27, 0.10), shell, 0.045)      # upper shell: the hero surface
    top.modifiers.new('t', 'SIMPLE_DEFORM').deform_method = 'TAPER'; top.modifiers['t'].factor = 0.12; top.modifiers['t'].deform_axis = 'X'
    box((0, 0, zb - 0.02), (0.56, 0.22, 0.07), dark, 0.03)                 # belly: dark, recessed, holds the hips' inner halves
    box((0, 0, zb + 0.0), (0.585, 0.255, 0.006), dark, 0.002)              # shadow-gap parting line, constant around
    # head: low wedge, glass visor band, two lenses behind it
    box((0.335, 0, zb + 0.055), (0.12, 0.17, 0.08), shell, 0.035)
    box((0.392, 0, zb + 0.06), (0.012, 0.15, 0.032), glass, 0.01)
    for ys in (1, -1):
        blob((0.397, ys * 0.04, zb + 0.06), (0.006, 0.012, 0.012), lens)
    # C: machined legs. hip drum = ring-grooved can, thigh = paired plates with a pocket, pushrod visible
    for xs in (1, -1):
        for ys in (1, -1):
            hip = Vector((xs * hx, ys * hy, zb))
            foot = Vector((xs * hx - 0.02, ys * hy, 0.025))
            d = (hip - foot).length
            a = math.acos(min(1, d / (2 * L)))
            u = (foot - hip).normalized()
            ang = math.atan2(u.z, u.x) - a
            knee = hip + Vector((math.cos(ang) * L, 0, math.sin(ang) * L))
            disc(hip, 0.06, 0.075, metal)
            disc(hip + Vector((0, ys * 0.039, 0)), 0.05, 0.004, dark)
            disc(hip + Vector((0, ys * 0.041, 0)), 0.035, 0.004, acc)        # the one accent: hip cap ring
            # thigh: two plates with a shadow gap between
            for o in (-0.018, 0.018):
                p, q = hip + Vector((0, ys * (0.045 + o), 0)), knee + Vector((0, ys * (0.045 + o), 0))
                tt = (q - p); n = tt.normalized()
                bpy.ops.mesh.primitive_cube_add(location=(p + q) / 2); t = bpy.context.object
                t.scale = (tt.length / 2 + 0.03, 0.006, 0.028)
                t.rotation_euler = (0, -math.atan2(n.z, n.x), 0)
                bpy.ops.object.transform_apply(scale=True)
                put(t, metal, bevel=0.005)
            # pushrod in the gap
            rod(hip + Vector((-0.03 * xs * 0 + 0.0, ys * 0.045, 0.03)), knee + Vector((0, ys * 0.045, 0.02)), 0.006, dark)
            disc(knee + Vector((0, ys * 0.045, 0)), 0.026, 0.05, metal)
            # shin: tapered blade to the paw
            rod(knee + Vector((0, ys * 0.045, 0)), foot + Vector((0, ys * 0.045, 0)), 0.014, metal)
            blob(foot + Vector((0, ys * 0.045, 0)), (0.026, 0.024, 0.024), dark)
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


VIEWS = {'34': (-35, 15, 2.4), 'side': (-90, 4, 2.6)}
for name, cfg in CONCEPTS.items():
    sc, cam = frog(cfg)
    for vn, (az, el, dist) in VIEWS.items():
        t = Vector((0, 0, 0.26))
        a, e = math.radians(az), math.radians(el)
        cam.location = t + dist * Vector((math.cos(e) * math.cos(a), math.cos(e) * math.sin(a), math.sin(e)))
        cam.rotation_euler = (t - cam.location).to_track_quat('-Z', 'Y').to_euler()
        sc.render.filepath = f'{OUT}/{name}-{vn}.png'
        bpy.ops.render.render(write_still=True)
