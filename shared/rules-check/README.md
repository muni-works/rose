# Rules check

A clean DRC only counts with the design's own rules. This check compares the classes and limits KiCad really applies with the ones in the Loon, and tries them out.

```
vcad export board.loon board.vcad --no-cache
node shared/rules-check/rules.ts board.vcad board.kicad_pcb --volts FILE --signed FILE --kicad [--json]
node --test shared/rules-check/rules.test.ts
```

Needs Node 22.18 or later, and Docker for `--kicad`. It has no other dependencies.

Give it the final board, with its `.kicad_pro` and `.kicad_dru` beside it under the same name.

| Line | Meaning |
|---|---|
| Wrong | KiCad allows less than the Loon, a net is in the wrong class, a check is switched off, a gap that's too narrow isn't reported, or the DRC found something nobody has signed |
| Open | Not checked, or not signed |
| Note | For information, such as a limit stricter than the Loon's |

It passes only with nothing wrong and nothing open.

## Where KiCad takes its rules from

- **Classes in the board file come first.** If the `.kicad_pcb` has any `net_class`, KiCad 10.0.9 ignores the classes in the `.kicad_pro`. They're gone once KiCad saves the board, and then the project's count. So both have to be right.
- **The limits** (smallest clearance, track, hole and ring, copper to edge, hole to hole) always come from the `.kicad_pro`.
- **Rules in the `.kicad_dru` win over the classes.** One that switches a distance off is wrong. One that allows less than the widest class is open, for a person to read.

## Voltages, not only names

`--volts` is the file the [voltage check](../voltage-check/README.md) uses. Every net that can reach 30 V or more in a fault must be in a class. A net with no voltage and no class is open.

Every class with such a net needs a signed reason for its distance, in the file for `--signed`:

```json
{ "distances": { "HV": { "clearance": 0.3, "upTo": 58, "by": "name", "why": "standard and edition; inner or outer layer; covered or bare; how much dirt and moisture" } } }
```

The reason is void if the clearance gets smaller or the voltage higher.

**Open on every board: nobody has written down where 0.2 mm for 58 V comes from.** For comparison, IPC-2221C (2023), table 6-1, for 51 to 100 V:

| Copper | Smallest distance |
|---|---|
| Inner layer | 0.1 mm |
| Outer layer under solder mask | 0.3 mm |
| Outer layer with conformal coating | 0.13 mm |
| Outer layer, bare | 0.64 mm |
| Bare leads and pads of parts | 0.5 mm |

Up to 3050 m. The bare outer layer and the bare leads are the rows for that height. These values come from the source of KiCad's calculator and from a second published copy that agrees, not from the standard itself. For 31 to 50 V only the bare leads differ: 0.4 mm.

So 0.2 mm would be enough on inner layers, but not on outer ones. A class has one distance for all of them. Many chips have pads closer together than 0.5 mm, and that needs its own reason.

## In KiCad

`--kicad` does two things in KiCad 10.0.9, both on scratch copies:

- **It tries the rules.** The copy has the board's own rules and none of its parts or copper. On it, every net of every class gets a track 0.02 mm too close to another net, and one 0.02 mm further away than it has to be. KiCad must report the first and not the second. The default class is tried on one net.
- **It runs the DRC of the whole board**, planes refilled, with exactly the files it compared, and prints their checksums.

**It counts every distance, width, hole and edge rule at any severity.** KiCad calls some of them only a warning, `hole_to_hole` for one, so counting errors alone misses them. Excluded violations count too.

The same file as above signs what's left, by type and with its number. If the number changes, the signature is void:

```json
{
  "found": { "clearance": { "count": 5, "by": "name", "why": "each one explained, or where that's written" } },
  "ignored": { "track_width": { "by": "name", "why": "why KiCad doesn't have to report it" } },
  "excluded": { "count": 1, "by": "name", "why": "" }
}
```

Shorts, crossing tracks and open connections can't be signed, nor can a type at KiCad's limit of 199.

## What it can't see

- Whether a signed reason is right.
- Silkscreen, courtyards and library differences. It doesn't count those.
- Inner layers in the proof: the tracks are on the top layer.
- Track widths of a class. KiCad only checks the smallest width of the whole board, so the power check has to measure the rest.
- Nets below 30 V. Bare leads need 0.25 mm from 16 V on in the same table.
