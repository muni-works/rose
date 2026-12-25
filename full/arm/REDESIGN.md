# Full arm (lymb, lymb max): must fix in the redesign

Start the redesign from this list. On hold until Cam picks it up again. Nothing here may be made before it's fixed.

1. **RS04 joint plates don't fit the motor,** at its back and at its output. Details: [arm/fab-kit/README.md](https://github.com/muni-works/rose/blob/mini-look-locked-2026-12-25/arm/fab-kit/README.md).
2. **RS02s are held by their back,** which has no threads for it. They mount by the front only. Details: [arm/fab-bones/README.md](https://github.com/muni-works/rose/blob/mini-look-locked-2026-12-25/arm/fab-bones/README.md).
3. **`lymb-pro/shoulder-bone`: the tube covers about three quarters of each of four screw holes** (holes 26.0 mm from the centre, tube wall from 22.2 to 27.9 mm). Move the holes out or use a smaller tube, and leave room for the screw heads. Look for the same mistake wherever a tube ends on a screwed plate.
4. **Several cross-holes through one thin tube, and plates tangent to a tube,** can export wrong in vcad. Check whether that's fixed before using them again.
