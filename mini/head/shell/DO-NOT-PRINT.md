# Do not print anything in this folder

**The rear half got holes and a duct for the air.** Its file now holds two closed bodies, shell and the duct's low part, that overlap inside the wall, so the slicer has to fuse them. **Slice it first and check in the layers that the overlap is solid, all along the joint.** Some slicers and print services count twice-covered areas as empty. Tell a print service about the two bodies. Both are measured independently: closed, nothing over 0.2 off. The air itself is only calculated, see README.md. Push and stress are calculated on this file and pass, but only with a solid overlap. The two spring hooks at the top are not tried yet. This note goes away after the look at the slicer's layers.

**The same goes for the two battery holders:** `battery-front` is two bodies (holder and shelf), `battery-rear` too (tray and hood).
