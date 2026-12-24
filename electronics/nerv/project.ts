// Writes the classes and limits of the Loon file into KiCad's project file, so KiCad checks the board with our own rules.
//   node project.ts nerv.vcad nerv.kicad_pro
import { readFileSync, writeFileSync } from 'node:fs'

type Rule = { name: string; traceWidth: number; clearance: number; viaDiameter: number; viaDrill: number }

const [from, to] = process.argv.slice(2)
if (!from || !to) throw new Error('node project.ts nerv.vcad nerv.kicad_pro')
const rules = JSON.parse(readFileSync(from, 'utf8')).pcb?.rules
if (!rules?.defaultRules || !rules.classRules?.length) throw new Error('no classes in the Loon export')

const project = JSON.parse(readFileSync(to, 'utf8'))
const all: Rule[] = [rules.defaultRules, ...rules.classRules]
const base = project.net_settings.classes.find((c: { name: string }) => c.name === 'Default')
project.net_settings.classes = all.map((r, i) => ({
  ...base,
  name: r.name,
  priority: i === 0 ? 2147483647 : i - 1,
  clearance: r.clearance,
  track_width: r.traceWidth,
  via_diameter: r.viaDiameter,
  via_drill: r.viaDrill,
}))
project.net_settings.netclass_patterns = Object.entries(rules.netClassAssignments as Record<string, string[]>)
  .flatMap(([netclass, nets]) => nets.map(pattern => ({ netclass, pattern })))
const smallest = (f: (r: Rule) => number) => Math.min(...all.map(f))
Object.assign(project.board.design_settings.rules, {
  min_clearance: smallest(r => r.clearance),
  min_track_width: smallest(r => r.traceWidth),
  min_via_diameter: smallest(r => r.viaDiameter),
  min_through_hole_diameter: smallest(r => r.viaDrill),
  min_via_annular_width: 0.1,
  min_hole_clearance: 0.19,
  min_copper_edge_clearance: rules.edgeClearance,
  min_hole_to_hole: rules.holeToHole,
})
writeFileSync(to, JSON.stringify(project, null, 2) + '\n')
console.log(`${all.length} classes, ${project.net_settings.netclass_patterns.length} nets in them`)
