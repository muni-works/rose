// Checksum of an exported .vcad design tree. vcad writes the same tree with its keys in a different order each time, so sort them first.
import { createHash } from 'node:crypto'
import { readFileSync } from 'node:fs'
const sort = v => Array.isArray(v) ? v.map(sort) : v && typeof v === 'object' ? Object.fromEntries(Object.keys(v).sort().map(k => [k, sort(v[k])])) : v
export const sum = s => createHash('sha256').update(s).digest('hex').slice(0, 16)
export const treeSum = file => sum(JSON.stringify(sort(JSON.parse(readFileSync(file)))))
