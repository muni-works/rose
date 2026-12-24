// Parts list and placement list for the assembler, from the board KiCad checked and nerv.parts.json.
//   node order.ts nerv.kicad_pcb pos.csv OUT
// A part is found by its value and its footprint together. Change either one and its entry no longer counts, so an old part number can't stay behind.
import { readFileSync, writeFileSync } from 'node:fs'

type Part = { value: string; footprint: string; maker: string; mpn: string; lcsc: string }
const [pcb, pos, out] = process.argv.slice(2)
if (!pcb || !pos || !out) throw new Error('node order.ts nerv.kicad_pcb pos.csv OUT')
const parts: Part[] = JSON.parse(readFileSync(new URL('nerv.parts.json', import.meta.url), 'utf8'))
const key = (value: string, footprint: string) => `${value.replace(/ \(.*$/, '')}|${footprint}`
const table = new Map(parts.map((p) => [`${p.value}|${p.footprint}`, p]))
const wrong: string[] = []
if (table.size !== parts.length) wrong.push('nerv.parts.json: two entries for the same value and footprint')

const board = readFileSync(pcb, 'utf8').split(/\n\t\(footprint /).slice(1).map((f) => ({
  ref: f.match(/"Reference" "([^"]+)"/)![1],
  value: f.match(/"Value" "([^"]*)"/)![1],
  footprint: f.match(/^"([^"]+)"/)![1].replace(/^.*:/, ''),
  fitted: !/\n\t\t\(attr [^)]*exclude_from_bom/.test(f) && !/\n\t\t\(attr [^)]*dnp/.test(f),
}))
const lines = new Map<string, Part & { refs: string[] }>()
const used = new Set<string>()
for (const b of board.filter((b) => b.fitted)) {
  const k = key(b.value, b.footprint)
  const p = table.get(k)
  if (!p || !p.mpn || !p.lcsc) { wrong.push(`${b.ref}: no part number for ${k}`); continue }
  used.add(k)
  // One line per part number, also if two values on the board use the same part.
  const line = lines.get(p.mpn) ?? { ...p, refs: [] }
  if (line.footprint !== p.footprint && !/_XT30|^AMASS/.test(p.footprint)) wrong.push(`${p.mpn}: used on two footprints, ${line.footprint} and ${p.footprint}`)
  line.refs.push(b.ref)
  lines.set(p.mpn, line)
}
for (const k of table.keys()) if (!used.has(k)) wrong.push(`nerv.parts.json: ${k} isn't on the board`)

const placed = readFileSync(pos, 'utf8').trim().split('\n').slice(1).map((l) => l.match(/("[^"]*"|[^,]+)/g)!.map((x) => x.replace(/^"|"$/g, '')))
const have = new Set(placed.map((p) => p[0]))
for (const b of board) if (b.fitted !== have.has(b.ref)) wrong.push(`${b.ref}: in only one of the two lists`)
if (wrong.length) { console.log(wrong.join('\n')); process.exit(1) }

const byRef = (a: string, b: string) => a.localeCompare(b, 'en', { numeric: true })
const cell = (s: string) => (/[",]/.test(s) ? `"${s.replaceAll('"', '""')}"` : s)
const csv = (rows: string[][]) => rows.map((r) => r.map(cell).join(',')).join('\n') + '\n'
const bom = [...lines.values()].map((l) => ({ ...l, refs: l.refs.sort(byRef) })).sort((a, b) => byRef(a.refs[0], b.refs[0]))
writeFileSync(`${out}/nerv_bom.csv`, csv([['Comment', 'Designator', 'Footprint', 'Quantity', 'Manufacturer', 'MPN', 'LCSC Part #'],
  ...bom.map((l) => [l.value, l.refs.join(','), l.footprint, String(l.refs.length), l.maker, l.mpn, l.lcsc])]))
writeFileSync(`${out}/nerv_cpl.csv`, csv([['Designator', 'Mid X', 'Mid Y', 'Layer', 'Rotation'],
  ...placed.sort((a, b) => byRef(a[0], b[0])).map((p) => [p[0], `${(+p[3]).toFixed(3)}mm`, `${(+p[4]).toFixed(3)}mm`, p[6] === 'top' ? 'Top' : 'Bottom', String(((+p[5] % 360) + 360) % 360)])]))
console.log(`${placed.length} parts, ${bom.length} part numbers, ${placed.filter((p) => p[6] === 'top').length} on top`)
