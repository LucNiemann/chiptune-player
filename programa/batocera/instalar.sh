#!/bin/bash
# Chiptune Player no Batocera e no RetroPie (Raspberry Pi 4/5 de 64 bits, e PC). Copyright (C) 2026 Luc Niemann, GPL 3.
# Instala (ou atualiza) e põe o programa no menu "Ports", para abrir e usar com o controle.
#   Uso, no terminal do aparelho:  curl -L https://raw.githubusercontent.com/LucNiemann/chiptune-player/main/programa/batocera/instalar.sh | bash
#   Com um arquivo já baixado:     bash instalar.sh Chiptune.Player_x_aarch64.AppImage
set -e
case "$(uname -m)" in
  aarch64|arm64) ARQ=aarch64;;
  x86_64) ARQ=amd64;;
  *) echo "Este sistema é de 32 bits ($(uname -m)). O Chiptune Player precisa de um sistema de 64 bits."; exit 1;;
esac
if [ -d /userdata/roms ]; then PORTS=/userdata/roms/ports; DEST=/userdata/system/chiptune-player
elif [ -d "$HOME/RetroPie/roms" ]; then PORTS="$HOME/RetroPie/roms/ports"; DEST="$HOME/.local/share/chiptune-player-app"
else echo "Não achei o Batocera nem o RetroPie. Num Linux comum, use o .deb ou o .AppImage direto."; exit 1; fi
TMP="$(dirname "$DEST")/.chiptune-player-novo"; rm -rf "$TMP"; mkdir -p "$TMP" "$PORTS"
trap 'rm -rf "$TMP"' EXIT
if [ -n "$1" ]; then cp "$1" "$TMP/cp.AppImage"
else
  echo "Procurando a versão mais nova..."
  URL=$(curl -fsSL https://api.github.com/repos/LucNiemann/chiptune-player/releases/tags/teste | grep -o "https://[^\"]*_${ARQ}\.AppImage\"" | tr -d '"' | head -1)
  [ -n "$URL" ] || { echo "Não achei o arquivo para baixar."; exit 1; }
  echo "Baixando $(basename "$URL")"; curl -fL --progress-bar -o "$TMP/cp.AppImage" "$URL"
fi
chmod +x "$TMP/cp.AppImage"
echo "Abrindo o pacote..."
(cd "$TMP" && ./cp.AppImage --appimage-extract >/dev/null)     # aberto numa pasta: não precisa de FUSE e abre mais rápido
[ -x "$TMP/squashfs-root/AppRun" ] || { echo "O pacote não abriu."; exit 1; }
rm -rf "$DEST"; mv "$TMP/squashfs-root" "$DEST"
cat > "$PORTS/Chiptune Player.sh" <<F
#!/bin/bash
# feito pelo instalador do Chiptune Player
export RG_SEM_ATUALIZAR=1                  # para atualizar: rode o instalador de novo
export WEBKIT_DISABLE_DMABUF_RENDERER=1    # evita a tela em branco em algumas placas de vídeo
if [ -z "\$DISPLAY" ] && [ -z "\$WAYLAND_DISPLAY" ]; then
  if [ -d /userdata/system ]; then export DISPLAY=:0
  elif command -v xinit >/dev/null; then exec xinit "$DEST/AppRun" --tela-cheia -- :0 vt\$(fgconsole 2>/dev/null || echo 1)
  else echo "Falta o pacote xinit: sudo apt install xinit xserver-xorg"; sleep 6; exit 1; fi
fi
exec "$DEST/AppRun" --tela-cheia "\$@" > /tmp/chiptune-player.log 2>&1
F
chmod +x "$PORTS/Chiptune Player.sh"
echo
echo "Pronto! Atualize a lista de jogos no menu e procure em Ports: Chiptune Player"
echo "Controle: direcional anda, A aperta, B volta, X ou Start toca e pausa, L1/R1 troca de música, L2/R2 volume, Select+Start sai."
