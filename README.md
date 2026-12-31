# Chiptune Player

**Português** · [English](#english)

Toca música de videogame no navegador **com o som do chip original**, do jeito que o console tocava. Feito por
Luc Niemann para o blog [Registro Gamer](https://lucniemanngames.blogspot.com), onde roda como gadget.

- **Formatos de chip:** VGM/VGZ, GYM, XGM/XGC/XG2, MSDK (MegaSampleDK), NSF/NSFE, SPC, GBS, HES, KSS, AY, SAP, SID, MDX, PSF/PSF2, GSF, USF, 2SF,
  SNSF, SSF.
- **Módulos de tracker:** MOD, S3M, XM, IT/MPTM, AHX, Furnace (.fur, .dmf), FamiTracker (.ftm, .0cc, .dnm),
  TFM Music Maker, VGM Music Maker, BambooTracker, SnoozeTracker e outros; **MIDI** com SoundFont.
- **Áudio gravado:** MP3, WAV, FLAC, OGG/Opus, M4A/AAC, WMA, APE e mais, abrindo arquivos e pastas do aparelho.
- Acervo com milhares de músicas, playlists, visualizador, canais com mudo/solo, volume igualado por faixa
  (ganho medido antes) e controles de mídia do sistema.

## Estrutura

- `gadget/chiptune-player.html` — o gadget do Blogger (cole num gadget "HTML/JavaScript").
- `player/` — o motor: `player.html` + `rg-player.js` e os emuladores de cada chip compilados para WebAssembly.

O blog carrega os arquivos de `lucniemann.github.io/registro-gamer/chiptune-player/`; este repositório é a casa
oficial do código e é atualizado junto.

## Licença

**GNU GPL versão 3 ou posterior, com termos adicionais de crédito** ([LICENSE](LICENSE) e
[ADDITIONAL-TERMS.md](ADDITIONAL-TERMS.md)). Pode usar, estudar, modificar e distribuir, desde que:

- mantenha os avisos de autor e um **crédito visível** "Baseado em Chiptune Player, de Luc Niemann" com o link deste
  repositório;
- libere o código das suas mudanças sob a mesma licença;
- use outro nome no seu projeto.

Os emuladores e bibliotecas de terceiros mantêm as próprias licenças ([player/LICENCAS.txt](player/LICENCAS.txt)).

---

## English

Plays video game music in the browser **with the original chip sound**, the way the console played it. Made by
Luc Niemann for the [Registro Gamer](https://lucniemanngames.blogspot.com) blog, where it runs as a gadget.

- **Chip formats:** VGM/VGZ, GYM, XGM/XGC/XG2, MSDK (MegaSampleDK), NSF/NSFE, SPC, GBS, HES, KSS, AY, SAP, SID, MDX, PSF/PSF2, GSF, USF, 2SF, SNSF, SSF.
- **Tracker modules:** MOD, S3M, XM, IT/MPTM, AHX, Furnace (.fur, .dmf), FamiTracker (.ftm, .0cc, .dnm), TFM Music
  Maker, VGM Music Maker, BambooTracker, SnoozeTracker and more; **MIDI** with a SoundFont.
- **Recorded audio:** MP3, WAV, FLAC, OGG/Opus, M4A/AAC, WMA, APE and more, from files and folders on your device.
- A library of thousands of songs, playlists, visualizer, per-channel mute/solo, per-track loudness matching and
  system media controls.

`gadget/chiptune-player.html` is the Blogger gadget; `player/` is the engine (`player.html` + `rg-player.js` and each
chip's emulator compiled to WebAssembly).

### License

**GNU GPL version 3 or later, with additional attribution terms** ([LICENSE](LICENSE) and
[ADDITIONAL-TERMS.md](ADDITIONAL-TERMS.md)): keep the author notices and a **visible credit** "Based on Chiptune
Player by Luc Niemann" linking to this repository, release your changes under the same license, and use a different
name. Third-party emulators and libraries keep their own licenses ([player/LICENCAS.txt](player/LICENCAS.txt)).
