#!/bin/sh
cd "$(dirname "$0")" || exit 1
for f in surface.frag transition.frag transitions/*.frag; do
    qsb --glsl "100es,120,150" --hlsl 50 --msl 12 -o "$f.qsb" "$f" 2>/dev/null ||
        qsb --glsl "300es,150" --hlsl 50 --msl 12 -o "$f.qsb" "$f"
done
