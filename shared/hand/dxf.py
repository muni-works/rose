"""Writes flat parts (lines, arcs, circles, mm) as R12 DXF and as SVG previews. Used by fab4.py."""
import math


def bounds(items):
    xs, ys = [], []
    for it in items:
        if it[0] == 'circle':
            (cx, cy), r = it[1], it[2]
            xs += [cx - r, cx + r]
            ys += [cy - r, cy + r]
        elif it[0] == 'line':
            xs += [it[1][0], it[2][0]]
            ys += [it[1][1], it[2][1]]
        else:
            p, q, c = it[1], it[2], it[3]
            r = math.hypot(p[0] - c[0], p[1] - c[1])
            xs += [c[0] - r, c[0] + r]
            ys += [c[1] - r, c[1] + r]
    return min(xs), min(ys), max(xs), max(ys)


def flatten(outline, holes):
    items = list(outline)
    for h in holes:
        if isinstance(h, list):
            items += h
        else:
            items.append(h)
    return items


def dxf_entities(items, dx=0.0, dy=0.0, layer='CUT'):
    out = []
    for it in items:
        if it[0] == 'line':
            (x1, y1), (x2, y2) = it[1], it[2]
            out += ['0', 'LINE', '8', layer, '10', '%.4f' % (x1 + dx), '20', '%.4f' % (y1 + dy),
                    '11', '%.4f' % (x2 + dx), '21', '%.4f' % (y2 + dy)]
        elif it[0] == 'circle':
            (cx, cy), r = it[1], it[2]
            out += ['0', 'CIRCLE', '8', layer, '10', '%.4f' % (cx + dx), '20', '%.4f' % (cy + dy), '40', '%.4f' % r]
        else:
            p, q, c, ccw = it[1], it[2], it[3], it[4]
            r = math.hypot(p[0] - c[0], p[1] - c[1])
            a0 = math.degrees(math.atan2(p[1] - c[1], p[0] - c[0]))
            a1 = math.degrees(math.atan2(q[1] - c[1], q[0] - c[0]))
            s, e = (a0, a1) if ccw else (a1, a0)     # DXF arcs run counter-clockwise from start to end
            out += ['0', 'ARC', '8', layer, '10', '%.4f' % (c[0] + dx), '20', '%.4f' % (c[1] + dy),
                    '40', '%.4f' % r, '50', '%.4f' % (s % 360), '51', '%.4f' % (e % 360)]
    return out


def write_dxf(path, ents):
    with open(path, 'w') as f:
        f.write('\n'.join(['0', 'SECTION', '2', 'HEADER', '9', '$INSUNITS', '70', '4', '0', 'ENDSEC',
                           '0', 'SECTION', '2', 'ENTITIES'] + ents + ['0', 'ENDSEC', '0', 'EOF']) + '\n')


def svg_path(items, dx, dy, H):
    d = []
    for it in items:
        if it[0] == 'line':
            (x1, y1), (x2, y2) = it[1], it[2]
            d.append('<line x1="%.2f" y1="%.2f" x2="%.2f" y2="%.2f"/>' % (x1 + dx, H - (y1 + dy), x2 + dx, H - (y2 + dy)))
        elif it[0] == 'circle':
            (cx, cy), r = it[1], it[2]
            d.append('<circle cx="%.2f" cy="%.2f" r="%.2f"/>' % (cx + dx, H - (cy + dy), r))
        else:
            p, q, c, ccw = it[1], it[2], it[3], it[4]
            r = math.hypot(p[0] - c[0], p[1] - c[1])
            a0 = math.atan2(p[1] - c[1], p[0] - c[0])
            a1 = math.atan2(q[1] - c[1], q[0] - c[0])
            sweep = (a1 - a0) % (2 * math.pi) if ccw else (a0 - a1) % (2 * math.pi)
            large = 1 if sweep > math.pi else 0
            sf = 0 if ccw else 1          # SVG y is flipped
            d.append('<path d="M %.2f %.2f A %.2f %.2f 0 %d %d %.2f %.2f"/>' % (
                p[0] + dx, H - (p[1] + dy), r, r, large, sf, q[0] + dx, H - (q[1] + dy)))
    return d


def write_svg(path, placed, W, H, title):
    body = []
    for items, dx, dy in placed:
        body += svg_path(items, dx, dy, H)
    with open(path, 'w') as f:
        f.write('<svg xmlns="http://www.w3.org/2000/svg" viewBox="-5 -5 %.0f %.0f" width="%.0fmm" height="%.0fmm">\n'
                '<title>%s</title><rect x="0" y="0" width="%.0f" height="%.0f" fill="none" stroke="#bbb" stroke-dasharray="4 3"/>\n'
                '<g fill="none" stroke="#e8590c" stroke-width="0.6">\n%s\n</g></svg>\n'
                % (W + 10, H + 10, W + 10, H + 10, title, W, H, '\n'.join(body)))
