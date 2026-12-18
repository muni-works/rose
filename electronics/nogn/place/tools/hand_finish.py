"""Close open connections one at a time, keeping a fix only when it strictly helps.

    python3 tools/hand_finish.py board.kicad_pcb       (system python; drives KiCad's python + kicad-cli)

For each unconnected item astar_fix can start from (NET:REF), on a scratch copy:
lay it alone (ASTAR_ONLY), refill zones, DRC; keep the copy only if the unconnected
count drops and no new non-silk violation appears, otherwise throw it away.
Logs each attempt to hand_finish.log.
"""
import glob, json, os, re, shutil, subprocess, sys

B = os.path.abspath(sys.argv[1])
HERE = os.path.dirname(os.path.abspath(__file__))
K = os.environ.get('KICAD_CLI', '/Applications/KiCad/KiCad.app/Contents/MacOS/kicad-cli')
KP = os.environ.get('KICAD_PY') or sorted(glob.glob('/Applications/KiCad/KiCad.app/Contents/Frameworks/Python.framework/Versions/*/bin/python3'))[0]
work = os.path.join(os.path.dirname(B), '_hand')
os.makedirs(work, exist_ok=True)
T = os.path.join(work, 'try.kicad_pcb')
shutil.copy(B[:-len('.kicad_pcb')] + '.kicad_pro', T[:-len('.kicad_pcb')] + '.kicad_pro')
log = open(os.path.join(os.path.dirname(B), 'hand_finish.log'), 'a')


def drc(board):
    j = os.path.join(work, 'd.json')
    subprocess.run([K, 'pcb', 'drc', '--format', 'json', '-o', j, board], capture_output=True)
    d = json.load(open(j))
    key = lambda v: (v['type'], tuple(sorted(i['description'] for i in v['items'])))
    hard = {key(v) for v in d['violations'] if not v['type'].startswith(('silk', 'lib_'))}
    return len(d['unconnected_items']), hard, j


def kpy(*a, env=None):
    return subprocess.run([KP, *a], capture_output=True, text=True, env=env, cwd=work)


n0, hard0, j0 = drc(B)
# which items can astar_fix start from: a dry listing pass (no ASTAR_ONLY match laid)
shutil.copy(B, T)
open(os.path.join(work, 'added.txt'), 'w').close()
r = kpy(os.path.join(HERE, 'astar_fix.py'), T, j0)
items = []
for line in r.stderr.splitlines():
    m = re.match(r'^(\S+)\s+(\S+)\s+(fixed|no path|path needs)', line)
    if m and '%s:%s' % (m[1], m[2]) not in items:
        items.append('%s:%s' % (m[1], m[2]))
print('start: %d unconnected, %d hard; %d candidate items' % (n0, len(hard0), len(items)), file=log, flush=True)
for it in items:
    shutil.copy(B, T)
    open(os.path.join(work, 'added.txt'), 'w').close()
    _, _, j = drc(T)
    r = kpy(os.path.join(HERE, 'astar_fix.py'), T, j, env=dict(os.environ, ASTAR_ONLY=it))
    if 'fixed:' not in r.stderr:
        why = [l for l in r.stderr.splitlines() if it.split(':')[0] in l and not l.startswith('/')]
        print('%-22s skip: %s' % (it, (why[-1].split(None, 2)[-1] if why else 'not attempted')), file=log, flush=True)
        continue
    kpy(os.path.join(HERE, 'fill_zones.py'), T)
    n1, hard1, _ = drc(T)
    new = hard1 - hard0
    if n1 < n0 and not new:
        shutil.copy(T, B)
        n0, hard0 = n1, hard1
        print('%-22s KEPT -> %d unconnected' % (it, n0), file=log, flush=True)
    else:
        print('%-22s dropped: unconnected %d->%d, new %s' % (it, n0, n1, sorted({k[0] for k in new}) or '-'), file=log, flush=True)
print('end: %d unconnected' % n0, file=log, flush=True)
