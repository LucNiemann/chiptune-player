#!/bin/sh
# Chiptune Player (programa) — compila o motor do Furnace (fork LucNiemann/furnace, branch registro-gamer) como
# biblioteca: rgfurnace.dll (Windows) / librgfurnace.so (Linux e Android). Só o tocador, sem a interface do Tracker.
# Uso: sh programa/furnace/compilar.sh pasta-de-saida [opções do cmake...]   (FURNACE_SRC = fonte já baixada)
set -e
SAIDA=$(mkdir -p "$1" && cd "$1" && pwd); shift
F=${FURNACE_SRC:-${RUNNER_TEMP:-/tmp}/furnace-rg}
if [ ! -d "$F/src" ]; then
  git clone -q --depth 1 -b registro-gamer https://github.com/LucNiemann/furnace "$F"
  (cd "$F" && git submodule update --init --depth 1 extern/fmt extern/json extern/adpcm extern/YM2414-LLE)
fi
B=${FURNACE_BUILD:-$F/build-rg}
cmake -S "$F" -B "$B" -DCMAKE_BUILD_TYPE=Release -DRG_PLAYER=ON -DRG_PLAYER_SHARED=ON -DBUILD_GUI=OFF -DUSE_SDL2=OFF \
  -DUSE_RTMIDI=OFF -DUSE_BACKWARD=OFF -DWITH_LOCALE=ON -DUSE_MOMO=ON -DWITH_PORTAUDIO=OFF -DWITH_JACK=OFF -DWITH_ASIO=OFF \
  -DUSE_FREETYPE=OFF -DWITH_INSTRUMENTS=OFF -DWITH_WAVETABLES=OFF -DWITH_DEMOS=OFF -DCMAKE_POSITION_INDEPENDENT_CODE=ON "$@"
cmake --build "$B" --config Release --parallel 4 --target rgfurnace
for f in "$B/Release/rgfurnace.dll" "$B/rgfurnace.dll" "$B/librgfurnace.so"; do [ -f "$f" ] && cp "$f" "$SAIDA/" && echo "pronto: $SAIDA/$(basename "$f")" && exit 0; done
echo "a biblioteca do Furnace não saiu"; exit 1
