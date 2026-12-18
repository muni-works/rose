"""nerv: how much room each option gives. Courtyard area by block (THT counted on both sides) vs board area (both sides)."""
import json
A=json.load(open('/private/tmp/claude-501/s/387491445372/scratchpad/areas.json'))
COL={'ports x5 + eFuses':'#e8a33d','PoE (boost + PSE + RJ45)':'#6c8ebf','pack input':'#d9534f','MCU, power, UI, rest':'#7a9e6a','extra CAN (3x MCP251863)':'#999'}
opts=[('A  as is: 85×56',[(85,56)],[]),('B  grow: 110×70',[(110,70)],[]),('C  grow: 120×75',[(120,75)],[]),
      ('D  cut PoE off this board, 85×56',[(85,56)],['PoE (boost + PSE + RJ45)']),('E  two stacked 85×56',[(85,56),(85,56)],[])]
S=2.0; out=['<svg xmlns="http://www.w3.org/2000/svg" width="1200" height="%d" font-family="Helvetica"><rect width="100%%" height="100%%" fill="#fff"/>'%(len(opts)*200+90)]
out.append('<text x="20" y="30" font-size="18" font-weight="bold">nerv: parts area vs board area (both sides). Routable ≈ 60% fill, 70% is hard, &gt;80% won\'t route.</text>')
for i,(t,boards,cut) in enumerate(opts):
  y0=60+i*200; cap=sum(2*w*h for w,h in boards)
  need={k:v for k,v in A.items() if k not in cut}; tot=sum(need.values()); fill=tot/cap
  x=20
  for w,h in boards:
    out.append(f'<rect x="{x}" y="{y0+20}" width="{w*S}" height="{h*S}" rx="{4*S}" fill="#2e5c3a"/>'); x+=w*S+8
  out.append(f'<text x="20" y="{y0+12}" font-size="15" font-weight="bold">{t}</text>')
  bx=440; bw=740; sc=bw/20000; xx=bx
  for k,v in need.items():
    out.append(f'<rect x="{xx}" y="{y0+40}" width="{v*sc}" height="40" fill="{COL[k]}"/>'); xx+=v*sc
  out.append(f'<rect x="{bx}" y="{y0+90}" width="{cap*sc}" height="14" fill="#2e5c3a"/>')
  for f,lab in ((0.6,'60%'),(0.8,'80%')):
    out.append(f'<line x1="{bx+cap*f*sc}" y1="{y0+30}" x2="{bx+cap*f*sc}" y2="{y0+108}" stroke="#000" stroke-dasharray="4 3"/><text x="{bx+cap*f*sc+3}" y="{y0+120}" font-size="11">{lab}</text>')
  c='#1a7f37' if fill<=0.62 else '#b8860b' if fill<=0.75 else '#c00'
  verdict='routable' if fill<=0.62 else 'tight' if fill<=0.75 else 'won\'t route'
  out.append(f'<text x="{bx}" y="{y0+150}" font-size="15" fill="{c}" font-weight="bold">parts {tot:.0f} mm² / board {cap:.0f} mm² = {100*fill:.0f}% fill: {verdict}</text>')
  if cut: out.append(f'<text x="{bx}" y="{y0+170}" font-size="12" fill="#333">PoE moves to its own board or the head side; the RJ45 stays only as data (or goes away)</text>')
ly=60+len(opts)*200; x=20
for k,c in COL.items():
  out.append(f'<rect x="{x}" y="{ly}" width="14" height="14" fill="{c}"/><text x="{x+20}" y="{ly+12}" font-size="12">{k} ({A[k]:.0f})</text>'); x+=235
out.append('</svg>'); open('room_options.svg','w').write('\n'.join(out))
