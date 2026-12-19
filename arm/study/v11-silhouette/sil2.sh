cd /Users/cam/Developer/rose/.claude/worktrees/lymb-mini/arm
O=/private/tmp/claude-501/s/418375791096/scratchpad; S=/private/tmp/claude-501/s/424417978170/scratchpad/vt/release
PY="uv run -q --python 3.12 --with numpy --with scipy --with manifold3d==3.2.1 --with trimesh --with rtree --with networkx --with scikit-image python"
run(){ p=$1; b=$2; j=$3; shift 3; d=$O/sil2/$p-$b-$j; env -i PATH=$PATH HOME=$HOME $PY $O/scene_sil2.py $d $p $b $j "$@" > $d.log 2>&1
 cd $d && $S/vcad export $p.loon $p.vcad >/dev/null 2>&1 && for v in front:90:0 side:0:89.9; do IFS=: read n a e <<< "$v"; $S/vcad-render $p.vcad --format png --style shaded --azimuth=$a --elevation=$e --size 3000x3000 --fill 0.98 --trim -o $n.png >/dev/null 2>&1; done; cd - >/dev/null; }
for a in "lymb ROSE_ARM=v10" "max ROSE_ARM=v10 ROSE_ARM_TWIN_SH=1" "mini ROSE_ARM=lymb-mini"; do set -- $a; p=$1; shift
 run $p skin 90 "$@" & run $p bare 90 "$@" & done; wait
ls $O/sil2/*/*.png
