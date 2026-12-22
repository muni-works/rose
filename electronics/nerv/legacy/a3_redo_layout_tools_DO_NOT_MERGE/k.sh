#!/bin/sh
exec nice -n 10 docker run --rm --cpus 4 -u 1000 -e HOME=/tmp/a3tools/k10 -v /tmp:/tmp kicad/kicad:9.0.3 python3 "$@"
