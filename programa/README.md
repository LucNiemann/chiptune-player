# Chiptune Player — programa (Windows, Linux, macOS e Android)

O mesmo Chiptune Player do site, como programa instalado:

- **som nativo**: os formatos de chip (VGM/VGZ, NSF/NSFE, SPC, GBS, HES, AY, SID, MOD/XM/S3M/IT, MDX, V2M, MIDI,
  PSF, PSF2, USF, SSF, DSF (Dreamcast), SNSF, GSF, 2SF, NCSF, QSF, SAP, KSS (MSX, Master System, Game Gear), MO3 e os módulos raros
  do libopenmpt (AMS, C67, M15, MMS, NST, PLM, SFX, STP), os módulos que o Furnace abre e os do motor rgx: AdLib (RAD, A2M, HSC, D00,
  IMF, CMF...), YM, SNDH, PT3, VTX, PSG, PMD, HVL/AHX, PxTone, Organya, klystrack, WSR do WonderSwan e SPU do PlayStation) tocam no motor em C/C++ compilado para o
  sistema (`motor/` + `src-tauri/src/motor.rs` e `player.rs`), e o som sai direto pela placa de som — continua
  tocando com a janela minimizada ou a tela do celular apagada;
- o resto (bytebeat, PDX...) toca pelos motores do player web;
- normalização de volume: com o auto volume ligado, a faixa sem ganho medido (arquivo do aparelho, música nova) é
  medida antes de tocar, no motor nativo (`nativo_medir`), com a mesma conta do site; o ganho fica guardado;
- a interface é a do site (`ui/`, gerada por `gerar-ui.py`), funciona sem internet; o acervo online continua lá;
- abre músicas com duplo clique (associação de arquivos) e se atualiza sozinho pelo GitHub (Releases).
- recursos do player (iguais no site e no Android): atalhos de teclado e "pular para" (J), continuar de onde parou,
  timer para desligar, favoritas e mais tocadas, organizar e tirar duplicadas, barra com a forma de onda,
  velocidade e tom (WSOLA + reamostragem: `src-tauri/src/tempo.rs`, o mesmo do `rg-worklet.js`), MilkDrop (Butterchurn);
- só no PC (`src-tauri/src/pc.rs`): ícone na bandeja (fechar continua tocando), sempre no topo, modo mini,
  biblioteca (as pastas da aba LOCAL são lidas de novo ao abrir e ao voltar ao foco), status no Discord
  (precisa da variável `RG_DISCORD_ID` na compilação) e a forma de onda da faixa inteira, calculada pelo
  próprio programa num processo à parte (`chiptune-player --rg-onda ...`).
- escolha da saída de áudio (PC e Android: as placas de som do sistema; reamostra quando a placa nova tem outra taxa);
- só no PC: atalhos globais configuráveis (valem com o programa minimizado), e no Windows os botões anterior /
  tocar-pausar / próxima na miniatura da barra de tarefas (`src-tauri/src/miniatura.rs`).

## Compilar

```sh
sh programa/motor/baixar.sh          # bibliotecas de som (mesmas versões do player web)
python3 programa/gerar-ui.py         # interface
cd programa && npm install && npx tauri build
```

No Linux precisa de `libwebkit2gtk-4.1-dev libasound2-dev`. As versões para Windows (x64 e ARM64), Linux (x64 e ARM64),
macOS (Apple Silicon, sem assinatura da Apple: na primeira vez, botão direito → Abrir) e Android saem
sozinhas pelo GitHub Actions (`.github/workflows/programa.yml`) ao criar uma tag `v*`.

## Créditos

Bibliotecas de som: libvgm (ValleyBell), Game Music Emu (Shay Green / libgme), libxmp, libsidplayfp + reSIDfp,
mdxmini, V2 (Farbrausch / jgilje), FluidLite, zlib, Highly Theoretical, Highly Experimental e Highly Quixotic
(Neill Corlett / Christopher Snowhill), snsf9x (Snes9x), viogsf (VBA-M), vio2sf (DeSmuME, Christopher Snowhill), SSEQPlayer do in_xsf (Naram Qashat, a partir do FeOS Sound System de fincs),
lazyusf2, ASAP (Piotr Fusik), Furnace (tildearrow), AdPlug, AtariAudio (Arnaud Carré), ayumi, pt3player, pmdmini/PMDWin/fmgen,
HivelyTracker, libpxtone, organya.h, klystron, in_wsr (versão do Kodi), libkss (Mitsutaka Okazaki / digital-sound-antiques: emu2149, emu2212, emu2413,
emu8950, emu76489, kmz80 de Mamiya), som do VIC-20 e do TED (VICE), DAVE (ep128emu, Istvan Varga), D65010G031 e som do
Supervision (do Furnace; núcleo do Potator), yamaha-smaf-player (SMAF) e libopenmpt (OpenMPT Devs, com minimp3 e stb_vorbis) (créditos completos em player/LICENCAS.txt). Programa feito com Tauri e cpal.

## Batocera e RetroPie (Raspberry Pi 4 e 5, sistema de 64 bits)

No terminal do aparelho (no Batocera, por SSH ou F4):

    curl -L https://raw.githubusercontent.com/LucNiemann/chiptune-player/main/programa/batocera/instalar.sh | bash

O programa aparece em **Ports**, em tela cheia e com o controle funcionando. Para atualizar, rode de novo. Testado num Linux ARM64 com um
controle virtual (`.github/workflows/testar-joystick.yml`); ainda não foi testado num Raspberry Pi de verdade.
