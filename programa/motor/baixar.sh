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
# libkss: os chips (emu2149, emu2212, emu2413, emu8950, emu76489, kmz80) vêm como submódulos
[ -d libkss ] || { git clone -q https://github.com/digital-sound-antiques/libkss libkss; git -C libkss checkout -q f773522; git -C libkss submodule update -q --init --recursive; }
# libopenmpt: no programa, MO3 e os módulos raros que o libxmp não abre (o mesmo 0.8.11 do player web e do importador do Tracker)
# (quem já tinha o 0.7.22 baixa de novo)
[ ! -d openmpt ] || [ -f openmpt/soundlib/Load_cba.cpp ] || rm -rf openmpt
[ -d openmpt ] || git clone -q --depth 1 --branch libopenmpt-0.8.11 https://github.com/OpenMPT/openmpt.git openmpt
[ -d libsidplayfp ] || { git clone -q --depth 1 --branch v2.16.1 https://github.com/libsidplayfp/libsidplayfp libsidplayfp; }
# nuade (Daniel Collin, MIT): os formatos do Amiga; libtfmxaudiodecoder (Michael Schwendt, GPL 2+): TFMX
baixa emoon/nuade                       nuade 240c6ef3741880f741a3b922292611fb75395d5a
baixa mschwendt/libtfmxaudiodecoder     tfmx  84022f5d14e5593d31dec1e835e24dd91f7ef96b
[ -f tfmx/src/Config.h ] || printf '#define PACKAGE "libtfmxaudiodecoder"\n#define VERSION "1.0.18"\n' > tfmx/src/Config.h
# Registro Gamer: avanço rápido da barra de tempo (o SID não é emulado ciclo a ciclo enquanto avança) e o fim dos MUS
grep -q rg_sid_avanco libsidplayfp/src/builders/residfp-builder/residfp-emu.cpp || (cd libsidplayfp && patch -s -p1 < "$AQUI/alteracoes/residfp-avanco.patch")
# mdxmini: a alteração do Registro Gamer para calar vozes
if ! grep -q rgm_mdx_mute_mask mdxmini/src/mdxmml_ym2151.c; then (cd mdxmini/src && patch -s -p0 mdxmml_ym2151.c < "$AQUI/alteracoes/mdxmini-silenciar-vozes.patch"); fi
# Registro Gamer: volume de cada canal no player (Game Music Emu, libxmp, mdxmini, V2, libsidplayfp, libkss e OpenMPT)
volumes() { [ -f "$1/.rg-volumes" ] || { (cd "$1/$2" && patch -s -p1 < "$AQUI/alteracoes/$3-volumes.patch") && touch "$1/.rg-volumes"; }; }
volumes game-music-emu gme gme
volumes libxmp src libxmp
volumes mdxmini src mdxmini
volumes v2m-player src v2m
volumes libsidplayfp src sid
volumes libkss modules libkss
volumes openmpt soundlib openmpt
volumes nuade . nuade
volumes tfmx . tfmx
echo "bibliotecas prontas em $AQUI/libs"
