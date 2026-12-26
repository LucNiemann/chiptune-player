#!/bin/sh
# Copyright (C) 2026 Luc Niemann — SPDX-License-Identifier: GPL-3.0-or-later
# Monta a OpenBIOS (BIOS livre do PlayStation, projeto PCSX-Redux, licença MIT) para o tocador de PSF:
# gera ../fontes/he/openbios_z.h. Precisa de git, make, python3 e gcc-mipsel-linux-gnu / g++-mipsel-linux-gnu.
set -e
A=$(cd "$(dirname "$0")" && pwd); T=${1:-/tmp/openbios-rg}
[ -d "$T" ] || git clone -q --recursive https://github.com/pcsx-redux/nugget "$T"
cd "$T"; git checkout -q 273afc7cf07cbd38180b9c98e44e6e8c02696ac7; git checkout -q -- openbios; git apply "$A/openbios-chiptune-player.patch"
O="PREFIX=mipsel-linux-gnu FORMAT=elf32-tradlittlemips BOOT_MODE=psexe OPENBIOS_SHELL=shell RG_CHIPTUNE_PLAYER=1"
make -C openbios $O clean >/dev/null 2>&1; make -C openbios $O >/dev/null
P=$(mipsel-linux-gnu-nm openbios/openbios.elf | awk '/ rgPronto$/{print toupper(substr($1,length($1)-7))}')
python3 - "$P" "$A/../fontes/he/openbios_z.h" <<'FIM'
import sys, zlib
b = bytearray(open('openbios/openbios.bin', 'rb').read())
b[0x66000:0x7ff00] = bytes(0x7ff00 - 0x66000)   # as letras da tela não servem aqui
z = zlib.compress(bytes(b), 9)
s = """/* OpenBIOS (projeto PCSX-Redux, licenca MIT, Copyright (c) 2019 PCSX-Redux authors): BIOS livre do PlayStation, escrita do zero.
   Montada por openbios/montar.sh (alteracoes em openbios/openbios-chiptune-player.patch). Comprimida com zlib. */
#define OPENBIOS_RAW %d
#define OPENBIOS_PRONTO 0x%s
static const unsigned char openbios_z[%d] = {
""" % (len(b), sys.argv[1], len(z))
open(sys.argv[2], 'w').write(s + ''.join(','.join(map(str, z[i:i + 32])) + ',\n' for i in range(0, len(z), 32)) + '};\n')
FIM
echo "pronto: openbios_z.h"
