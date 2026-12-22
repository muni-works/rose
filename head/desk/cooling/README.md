# skul cooling and fit calculations

First-order checks behind the mini and pro cooling layout. Not measured on hardware.
Each file is standalone: `rustc -O --edition 2021 NAME.rs`. The fit checks take a shell STL exported from `../loon`.

- `cool`, `modes`, `intake`, `need`, `sunon`, `fan50`, `ver8`: heat, airflow, fan speed and noise
- `base2`: intake area through the base and neck bellows
- `room2`, `fit`, `stack8`: depth behind the mini's spine wall
- `insert6`, `leg`, `collar`: battery pack, battery legs against the head board, pro neck collar
- `stack8`, `edgeconn`: mini depth with the 8.0 mm module socket, connector height at the board edge
- `sink`, `room25`, `final`, `trip`: fins as an air path, room temperature, noise for the drawn openings, cut-off temperature
- `LIFT.md`: first estimate of the 1.2 kN lift path through the pro
- `yawheat`, `fanstop`: yaw motor beside the battery legs, shell temperature after a fan stop
- `basefem`: give and stress of the mini base, from the drawing's numbers or from an exported STL. `basestiff`: the older hand estimate
- `airtable`: the one room table, for any intake and foam area. `foam2`: foam area above the bars
- `r36`, `sect`, `air36`: what a wider neck hole would cost
- `spineplate`, `minimass`: spine wall as a heat plate for the yaw motor, weight and balance of the mini head
- `p28`: room limits with the Molicel P28A cell
- `putin`, `putin2`: can the assembled inside go into the shell and out again, by mesh and by the Loon numbers
- `rearpic`: before and after picture of the rear bottom edge. `rim`: wall left at the opening's corners
- `plugpath`, `fangap`, `collarnum`, `wirepath`: plug pushed in last on the mini, gap between fan and shell, the soft fan collar from its numbers, room for the neck wires
- `edgepic`, `ventpic`: small software renderer for pictures. `ventpic` makes `skul-vents.png` and counts the open areas
