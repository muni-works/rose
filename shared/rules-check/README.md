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
- **The limits** (smallest clearance, track, hole and ring, copper to edge, hole to hole) come from the `.kicad_pro`, unless the board's `setup` has old ones such as `trace_min`. With even one there, KiCad ignores all of the project's. That's wrong here.
- **Rules in the `.kicad_dru` win over the classes.** One that switches a distance off is wrong. One that allows less than the widest class, or than the bare pads of any high-voltage net here need (0.5 or 0.4 mm), is open for a person to read. The check doesn't work out a rule's condition, so that can also hit a rule for tracks or inner layers.

**Only the Loon is the source, never the project file.** A script or a save in KiCad can write a new project file without the classes, whichever program made the board. So run the check on every board, and again after every save.

## Voltages, not only names

`--volts` is the file the [voltage check](../voltage-check/README.md) uses. Every net that can reach 30 V or more in a fault must be in a class. A net with no voltage and no class is open, and one that shares a part with a high-voltage net is listed first: that's where a forgotten net hides. A net in a high-voltage class without a voltage is open too, and a voltage for a net the board doesn't have is wrong.

Every class with such a net needs a signed reason for its distance, in the file for `--signed`:

```json
{ "distances": { "HV": { "clearance": 0.3, "upTo": 58, "by": "name", "why": "working rule of 2026-12-22 from IPC-2221C table 6-1, second-hand, not yet compared with the standard; outer layers under solder mask" } } }
```

The reason is void if the clearance gets smaller or the voltage higher.

### The distances

Working rule, decided by the coordinator on 2026-12-22, for nets that can reach this voltage in a fault:

| Copper | 31 to 50 V | 51 to 100 V |
|---|---|---|
| Outer layer under solder mask | 0.3 mm | 0.3 mm |
| Bare pads and leads | 0.4 mm | 0.5 mm |
| Bare outer copper | 0.64 mm | 0.64 mm |
| Inner layers | 0.1 mm at least, 0.2 mm where there's room | the same |

**Where it comes from:** IPC-2221C (2023), table 6-1, up to 3050 m, read in the source of KiCad's calculator and in a second published copy that agrees, not in the standard itself. **Somebody has to compare it with the real standard before the first order,** and every signed reason has to say so. This isn't a safety isolation distance. Over 100 V it doesn't apply.

- **The class value is 0.3 mm.** A class has one distance for all layers. Less than 0.3 is wrong, signed or not.
- **Bare pads need their own rule in the `.kicad_dru`,** because the class only asks for 0.3. `--kicad` tries it on every high-voltage net. Tested in KiCad 10.0.9:

  ```
  (rule "bare pads HV"
    (condition "A.Type == 'Pad' && B.Type == 'Pad' && (A.NetClass == 'HV' || B.NetClass == 'HV')")
    (constraint clearance (min 0.5mm)))
  ```
- **A chip with pads closer than that needs its own rule and a signed reason per part:** the maker's rating and land pattern, the solder mask between the pads, dirt and moisture.
- **What counts is the voltage between the two pads,** as in the table, not the one to ground. The two pads of a gate resistor may be a few volts apart on a net at 50 V. Then a rule per group may allow less, signed with the largest difference a single fault can put there: over 50 V 0.5 mm, 31 to 50 V 0.4 mm, 16 to 30 V 0.25 mm. Such a rule names its parts and only covers their own two pads (`A.Parent == B.Parent`), or it lists both nets.
- **A rule that allows less,** for such a chip or for inner layers, is open until it's signed by name: `"less": { "U3 pads": { "by": "name", "why": "" } }`.
- **Bare outer copper isn't checked.** Where the mask is left open over tracks or areas, a person has to measure the 0.64 mm.

## In KiCad

`--kicad` does two things in KiCad 10.0.9, both on scratch copies:

- **It tries the rules.** The copy has the board's own rules and none of its parts or copper. On it, every net of every class gets a track 0.02 mm too close to another net, and one 0.02 mm further away than it has to be. KiCad must report the first and not the second. The default class is tried on one net. One track, hole, ring, pair of holes and distance to the edge just under each limit must be reported too.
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

Shorts, crossing tracks and open connections can't be signed, nor can a type with 199 or 499: KiCad stops listing there, so it means "at least". The boards for trying the rules stay below that, and every net has to show up by itself.

**Laying your own test short? Tie the test track to a pad of its own net.** A loose track that touches a foreign pad takes over that pad's net when KiCad 10.0.9 loads the board, so no short is reported and the test looks passed. Seen on ground pads. Pads without a net did report it. With the track tied to a pad of its own net, all 22 test shorts on nogn were reported.

## Track widths

KiCad's DRC never reports a track that's narrower than its class. It only knows the smallest width of the whole board. So the check compares each net with its class itself: the narrowest track, how much of the net's tracks is too narrow, and the longest narrow piece.

- **Too narrow is wrong.** A short neck at a pad can be signed, in the same file: `"necks": { "VIN": { "narrowest": 0.15, "length": 1.2, "by": "name", "why": "at U3 pin 4, carries 0.2 A" } }`. Narrower or longer than that, and the signature is void.
- **A net with more than twice as much copper in areas as in tracks is open instead.** The power check then has to show that the narrow tracks don't carry its current. It uses the areas as filled in the file, or their outlines if they aren't filled there.

## What it can't see

- Whether a signed reason is right.
- Silkscreen, courtyards and library differences. It doesn't count those.
- Inner layers in the proof: the tracks are on the top layer.
- Nets below 30 V. Bare leads need 0.25 mm from 16 V on in the same table.
