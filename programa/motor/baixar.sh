#!/bin/sh
# Chiptune Player (programa) — baixa as bibliotecas de som nas mesmas versões do player web (rg-motor)
# para motor/libs/. Uso: sh programa/motor/baixar.sh
set -e
AQUI=$(cd "$(dirname "$0")" && pwd)
mkdir -p "$AQUI/libs"; cd "$AQUI/libs"
baixa() { [ -d "$2" ] || { git clone -q "https://github.com/$1" "$2"; git -C "$2" checkout -q "$3"; }; }
baixa ValleyBell/libvgm          libvgm         b27cbcd
baixa libgme/game-music-emu      game-music-emu 579fc3b
baixa libxmp/libxmp              libxmp         5c63c2f
baixa mistydemeo/mdxmini         mdxmini        003531a
baixa jgilje/v2m-player          v2m-player     8a09be0
baixa divideconcept/FluidLite    FluidLite      4a01cf1
baixa madler/zlib                zlib           a28e8d5
[ -d libsidplayfp ] || { git clone -q --depth 1 --branch v2.16.1 https://github.com/libsidplayfp/libsidplayfp libsidplayfp; }
# mdxmini: a alteração do Registro Gamer para calar vozes
if ! grep -q rgm_mdx_mute_mask mdxmini/src/mdxmml_ym2151.c; then (cd mdxmini/src && patch -s -p0 mdxmml_ym2151.c < "$AQUI/alteracoes/mdxmini-silenciar-vozes.patch"); fi
echo "bibliotecas prontas em $AQUI/libs"
