# skul cooling and fit calculations

First-order checks behind the mini and pro cooling layout. Not measured on hardware.
Each file is standalone: `rustc -O --edition 2021 NAME.rs`. The fit checks take a shell STL exported from `../loon`.

- `cool`, `modes`, `intake`, `need`, `sunon`, `fan50`, `ver8`: heat, airflow, fan speed and noise
- `base2`: intake area through the base and neck bellows
- `room2`, `fit`, `stack8`: depth behind the mini's spine wall
- `insert6`, `leg`, `collar`: battery pack, battery legs against the head board, pro neck collar
- `edgepic`: small software renderer for pictures
