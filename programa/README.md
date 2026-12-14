# Chiptune Player — programa (Windows, Linux e Android)

O mesmo Chiptune Player do site, como programa instalado:

- **som nativo**: os formatos de chip (VGM/VGZ, NSF/NSFE, SPC, GBS, HES, AY, SID, MOD/XM/S3M/IT, MDX, V2M, MIDI)
  tocam no motor em C/C++ compilado para o sistema (`motor/` + `src-tauri/src/motor.rs` e `player.rs`),
  e o som sai direto pela placa de som — continua tocando com a janela minimizada ou a tela do celular apagada;
- os outros formatos (PSF, GSF, 2SF, USF, SSF, SNSF, Furnace, SAP, AHX...) tocam pelos motores do player web;
- a interface é a do site (`ui/`, gerada por `gerar-ui.py`), funciona sem internet; o acervo online continua lá;
- abre músicas com duplo clique (associação de arquivos) e se atualiza sozinho pelo GitHub (Releases).

## Compilar

```sh
sh programa/motor/baixar.sh          # bibliotecas de som (mesmas versões do player web)
python3 programa/gerar-ui.py         # interface
cd programa && npm install && npx tauri build
```

No Linux precisa de `libwebkit2gtk-4.1-dev libasound2-dev`. As versões para Windows, Linux e Android saem
sozinhas pelo GitHub Actions (`.github/workflows/programa.yml`) ao criar uma tag `v*`.

## Créditos

Bibliotecas de som: libvgm (ValleyBell), Game Music Emu (Shay Green / libgme), libxmp, libsidplayfp + reSIDfp,
mdxmini, V2 (Farbrausch / jgilje), FluidLite, zlib. Programa feito com Tauri e cpal.
