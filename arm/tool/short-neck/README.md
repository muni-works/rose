# Short mini neck: lock and catch ring in the torso
**Drawing only, do not make.** Plain round shapes to see whether it fits. No gaps between the lugs, no latch, bolt, threads, wires or tolerances.

![Cut open, upright](upright.png)
![Cut open, leaning by 10.8 degrees](leaning.png)

- **Blue** comes off with the head, **yellow** is the torso's half of the lock, **red** the lip and the crush ring, dark beside it the shoulder motors' nearest metal.
- In a hard fall blue and yellow lean together, the crush ring folds, and the yellow flange ends up behind the lip. The lip stands still on two legs, front and back.
- `lock_and_catch.mjs` checks 0, 4, 8 and 10.8 degrees, to the side and to the front. On a 0.2 mm grid: no clashes. The crush ring is only in the upright check, folding isn't modelled.
- Figures and what they assume: `body/chest-plan/NARROW.md`, "Lock and catch ring, first drawing".
