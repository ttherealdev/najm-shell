#!/bin/sh
cd "$(dirname "$0")" && qsb --glsl "100es,120,150" --hlsl 50 --msl 12 -o surface.frag.qsb surface.frag
