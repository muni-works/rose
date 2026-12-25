"""gryp v3 hero renders: alone (jaws up, standing on its chuk plate) and on the skinned lymb arms.

    uv run -q --with numpy --with manifold3d --with trimesh --with scipy --with pillow python -P render_gryp3.py WORK [names...] [--spp N]

names: alone-open alone-closed alone-drum mini-alone pro-open pro-closed pro-wrist mini-arm mini-wrist bare   (default: all)
PNGs land in arm/tool/render/ (the committed ones were converted to JPEG). VCAD_RENDER = a vcad-render with --photoreal (vcad-fast @ 7b994687d, branch render-look).
LYMB_ARM_DIR = the lymb arm folder (rose worktree lymb-mini, arm/), read only. Every render has a 9-minute timeout.

Mounting follows the shop's setup stills (lymb-setup-stills-scene.py in the side-session notes): gen_chuk's z = 0 is
the J7 output face, tools hang -Z = tool-link +x; gryp's chuk plate top sits on the interface plane z = -6.
Two things are changed for these pictures only, both flagged in GRYP-LOOK.md: the arm skin's J7 inlay is drawn in the
warm accent (the lymb skin has it Make green), and the chuk's aluminium parts are drawn black anodized.
"""
import math, os, re, subprocess, sys
import numpy as np
HERE = os.path.dirname(os.path.abspath(__file__))
ARM = os.environ.get('LYMB_ARM_DIR', os.path.expanduser('~/Developer/rose/.claude/worktrees/lymb-mini/arm'))
RENDER = os.environ['VCAD_RENDER']
OUT = os.path.join(HERE, 'render')
WARM = '0.95 0.33 0.045'
Q = dict(J1_yaw=-25, J2_sho_pitch=-50, J3_upper_roll=20, J4_elbow=100, J6_wrist_pitch=-45, J7_tool_roll=float(os.environ.get('GRYP_ROLL', 90 if os.environ.get('GRYP_V') == '4' else 180)))
AT = (0.0, 0.0, 0.045)


def render(loon, png, az, el, spp, size, fill, extra=()):
    cmd = [RENDER, loon, '--photoreal', '--spp', str(spp), '--backdrop', 'cyc', '--tonemap', 'neutral', '--vignette', '0.15',
           '--edge-radius', '0.4', '--azimuth=%s' % az, '--elevation=%s' % el, '--size', size, '--fill', str(fill), '--seed', '7', '-o', png] + list(extra)
    print(' '.join(cmd), flush=True)
    if os.path.exists(png):
        os.remove(png)
    for attempt in (1, 2):      # the first run on a cold geometry cache sometimes exits without a picture; the second is warm
        r = subprocess.run(cmd, timeout=540, stdout=subprocess.DEVNULL, stderr=subprocess.PIPE, text=True)
        if r.returncode == 0 and os.path.exists(png):
            return
    raise SystemExit('render failed: %s\n%s' % (png, r.stderr[-800:]))


V = os.environ.get('GRYP_V', '3')      # 3 = last joint (gryp3.py), 4 = wrist (gryp4.py)


def make(size, opening, detail):
    sys.path.insert(0, os.path.join(HERE, '..', '..', 'shared', 'hand'))
    if V == '4':
        import gryp4
        return gryp4.Gryp4(size, opening, detail=detail)
    import gryp3
    return gryp3.Gryp(size, opening, detail=detail)


def alone(work, name, size, opening, az, el, spp, bare=False):
    sys.path.insert(0, os.path.join(HERE, '..', '..', 'shared', 'hand'))
    import gryp3 as G
    g = make(size, opening, bare)
    fn = os.path.join(work, name + '.loon')
    open(fn, 'w').write(G.MATS + g.loon(work, tag=name, skip=('shell_a', 'shell_b') if bare else (), **G.FLIP))
    render(fn, os.path.join(OUT, 'gryp%s-%s.png' % (V, name)), az, el, spp, '1600x1400', 0.62)


# ---- gen_chuk's [assembly] -> placed parts (after the shop stills script)
def _match(s, i):
    d = 0
    for j in range(i, len(s)):
        d += (s[j] == '[') - (s[j] == ']')
        if d == 0:
            return j + 1


def chuk_parts(arm):
    r = subprocess.run([sys.executable, os.path.join(HERE, 'gen_chuk.py'), '--arm', arm, '--tool', '--locked'], capture_output=True, text=True, cwd='/')
    src, parts, i = r.stdout, [], 0
    while True:
        i = src.find('[part "', i)
        if i < 0:
            return parts
        e = _match(src, i); body = src[i + 1:e - 1]
        k = body.index('['); ke = _match(body, k)
        parts.append((re.match(r'part "([^"]+)" ', body).group(1), body[k:ke], re.search(r'"([^"]+)"\s*$', body[ke:]).group(1)))
        i = e


def on_arm(work, name, size, opening, spp, az=-55.0, el=18.0, wrist=False, cw='black'):
    if wrist:
        az, el = float(os.environ.get('GRYP_AZ', -70)), float(os.environ.get('GRYP_EL', 12))
    """One process per arm size: rose_fork reads its env at import."""
    rose, chuk_arm = {'gryp': ('v10', 'rs00'), 'mini': ('lymb-mini', 'el05')}[size]
    if os.environ.get('ROSE_ARM') != rose or os.environ.get('LYMB_CW') != cw:
        env = dict(os.environ, ROSE_ARM=rose, ROSE_ARM_TOOL='nub', ROSE_ARM_BARE='0', LYMB_CW=cw, PYTHONDONTWRITEBYTECODE='1')
        return subprocess.run([sys.executable, '-P', os.path.abspath(__file__), work, name, '--spp', str(spp)], env=env, check=True)
    sys.path.insert(0, ARM); sys.path.insert(0, os.path.dirname(ARM))
    import render_v10 as R
    import rose_fork as F
    sys.path.insert(0, os.path.join(HERE, '..', '..', 'shared', 'hand'))
    import gryp3 as G
    skip = [['tool', 'sheet'], ['tool', 'nub']] + (['base', 'turret', 'yoke', 'upper', 'cable'] if wrist else [])
    p = 'm' if size == 'mini' else 'l'
    a = R.arm({}, q=Q, at=list(AT), prefix=p, outdir=work, skin=True, tag='g3-%s%s' % (p, 'w' if wrist else ''), skip=skip)
    q = {k: math.radians(v) for k, v in Q.items()}
    Rt, tt = F.fk(q)['tool']
    Rc = ((0.0, 0.0, -1.0), (0.0, 1.0, 0.0), (1.0, 0.0, 0.0))      # chuk -> tool link
    Rw = F.mm_(Rt, Rc)
    tw = F.add(F.add(F.mv(Rt, F.sub((F.stations()['xt'], 0.0, F.Z_SH), F.ORIGIN['tool'])), tt), AT)
    g = make(size, opening, False)
    zoff = -g.seat() - 6.0
    Rn, tn = np.array(Rw), np.array(tw) * 1e3
    L, roots = [], []
    for nm, body, mat in chuk_parts(chuk_arm):
        L.append('[let c_%s %s]' % (nm, F.place_loon(Rw, tw, body)))
        roots.append('[root c_%s "%s"]' % (nm, {'alu': 'g_drum', 'steel': 'g_steel', 'pcb': 'g_pom'}[mat]))
    tool = G.MATS + '\n'.join(L + roots) + '\n' + g.loon(work, tag=name, R=Rn, t=tn + Rn @ np.array([0, 0, zoff]), skip=('chuk_tool_plate',),
                                                       place=lambda b: F.place_loon(Rw, tw, '[translate 0 0 %.3f %s]' % (zoff, b)))
    desk = '' if wrist else '[let dk [translate -190 -310 -30 [cube 820 540 30]]]\n[root dk "desk"]\n'
    src = R.photo(F.MATERIALS + '\n' + a) + R.skin_mats() + R.DESK_MATS + tool + desk
    src = re.sub(r'\[material "accent" [^\]]*\]', '[material "accent" %s 0.0 0.35]' % WARM, src)
    fn = os.path.join(work, name + '.loon')
    open(fn, 'w').write(src)
    render(fn, os.path.join(OUT, 'gryp%s-%s.png' % (V, name)), az, el, spp, os.environ.get('GRYP_SIZE', '1600x1400' if wrist else '1800x1500'), 0.8 if wrist else 0.92)


SHOTS = {
    'alone-open': lambda w, s: alone(w, 'alone-open', 'gryp', 70, 40, 16, s),
    'alone-closed': lambda w, s: alone(w, 'alone-closed', 'gryp', 0, 40, 16, s),
    'alone-drum': lambda w, s: alone(w, 'alone-drum', 'gryp', 100, -42, 16, s),
    'mini-alone': lambda w, s: alone(w, 'mini-alone', 'mini', 40, 40, 16, s),
    'bare': lambda w, s: alone(w, 'bare', 'gryp', 70, 40, 16, s, bare=True),
    'pro-open': lambda w, s: on_arm(w, 'pro-open', 'gryp', 80, s),
    'pro-closed': lambda w, s: on_arm(w, 'pro-closed', 'gryp', 0, s),
    'pro-wrist': lambda w, s: on_arm(w, 'pro-wrist', 'gryp', 80, s, wrist=True),
    'pro-wrist-closed': lambda w, s: on_arm(w, 'pro-wrist-closed', 'gryp', 0, s, wrist=True),
    'mini-arm': lambda w, s: on_arm(w, 'mini-arm', 'mini', 50, s),
    'mini-wrist': lambda w, s: on_arm(w, 'mini-wrist', 'mini', 50, s, wrist=True),
    'mini-wrist-closed': lambda w, s: on_arm(w, 'mini-wrist-closed', 'mini', 0, s, wrist=True),
}

if __name__ == '__main__':
    a = sys.argv[1:]
    work = os.path.abspath(a[0]); os.makedirs(work, exist_ok=True); os.makedirs(OUT, exist_ok=True)
    spp = int(a[a.index('--spp') + 1]) if '--spp' in a else 192
    names = [n for n in a[1:] if n in SHOTS] or list(SHOTS)
    for n in names:
        try:
            SHOTS[n](work, spp)
        except subprocess.TimeoutExpired:
            print('%s: render timed out, skipped' % n, flush=True)
