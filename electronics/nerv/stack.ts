// Writes the board maker's layer stack into the KiCad board. vcad only writes one total thickness.
//   node stack.ts nerv.stack.json nerv.kicad_pcb
import { readFileSync, writeFileSync } from 'node:fs'

type Layer = { copper?: string; prepreg?: string; core?: string; mm: number }
type Stack = { name: string; finish: string; maskEach: number; layers: Layer[] }

const [from, to] = process.argv.slice(2)
if (!from || !to) throw new Error('node stack.ts nerv.stack.json nerv.kicad_pcb')
const stack: Stack = JSON.parse(readFileSync(from, 'utf8'))
const board = readFileSync(to, 'utf8')

const onBoard = [...board.slice(0, board.indexOf('(setup')).matchAll(/"([^"]+\.Cu)" signal/g)].map(m => m[1])
const inStack = stack.layers.flatMap(l => (l.copper ? [l.copper] : []))
if (onBoard.join() !== inStack.join()) throw new Error(`copper layers differ: board ${onBoard}, stack ${inStack}`)
if (board.includes('(stackup')) throw new Error('the board already has a stack')

const layer = (name: string, type: string, rest: string) => `\t\t\t(layer "${name}"\n\t\t\t\t(type "${type}")\n${rest}\t\t\t)\n`
const thick = (mm: number) => `\t\t\t\t(thickness ${mm})\n`
let n = 0
const body = stack.layers.map(l =>
  l.copper
    ? layer(l.copper, 'copper', thick(l.mm))
    : layer(`dielectric ${++n}`, l.core ? 'core' : 'prepreg', `${thick(l.mm)}\t\t\t\t(material "${l.core ?? l.prepreg}")\n`))
const text = `\t\t(stackup\n${layer('F.Mask', 'Top Solder Mask', thick(stack.maskEach))}${body.join('')}${layer('B.Mask', 'Bottom Solder Mask', thick(stack.maskEach))}\t\t\t(copper_finish "${stack.finish}")\n\t\t\t(dielectric_constraints no)\n\t\t)\n`
const total = Number((stack.layers.reduce((s, l) => s + l.mm, 0) + 2 * stack.maskEach).toFixed(3))
const out = board.replace(/\(thickness [\d.]+\)/, `(thickness ${total})`).replace('\t(setup\n', `\t(setup\n${text}`)
if (!out.includes('(stackup')) throw new Error('no setup block found in the board')
writeFileSync(to, out)
console.log(`${stack.name}: ${inStack.length} copper layers, ${total} mm with solder mask`)
