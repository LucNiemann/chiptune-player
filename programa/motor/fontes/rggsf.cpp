// Chiptune Player (programa) — tocador de GSF (Game Boy Advance) sobre o viogsf (VBA-M, de kode54; fontes/viogsf).
// Ordem de carga do psflib (quem chama): _lib primeiro, a faixa depois, _lib2...
// Copyright (C) 2026 Luc Niemann — SPDX-License-Identifier: GPL-3.0-or-later
#include <stdint.h>
#include <string.h>
#include <stdlib.h>
#include <vector>
#include <zlib.h>
#include "vbam/gba/GBA.h"
#include "vbam/gba/Sound.h"

static uint32_t le32(const uint8_t* p) { return p[0] | (p[1] << 8) | (p[2] << 16) | ((uint32_t)p[3] << 24); }

struct Saida : GBASoundOut {
  std::vector<int16_t> fila;
  void write(const void* s, unsigned long bytes) { const int16_t* p = (const int16_t*)s; fila.insert(fila.end(), p, p + bytes / 2); }
};

static GBASystem* sys = 0;
static Saida saida;
static std::vector<uint8_t> rom;
static uint32_t entrada = 0; static bool temEntrada = false;
static size_t pos = 0;
static int mudos = 0, taxa = 44100;

void rgSoundGanho(GBASystem* gba, int i, float g);   // vbam/gba/Sound.cpp

extern "C" {

void gsf_begin(void) {
  if (sys) { CPUCleanUp(sys); delete sys; sys = 0; }
  rom.clear(); temEntrada = false; entrada = 0; saida.fila.clear(); pos = 0;
}

// um arquivo .gsf/.minigsf/.gsflib inteiro (PSF versão 0x22); devolve 0 se deu certo
int gsf_add_psf(const uint8_t* f, int len) {
  if (len < 16 || memcmp(f, "PSF", 3) != 0 || f[3] != 0x22) return -1;
  uint32_t rsv = le32(f + 4), prg = le32(f + 8);
  if (16ULL + rsv + prg > (unsigned)len) return -2;
  if (!prg) return 0;
  uLongf cap = 0x2000000 + 12;
  std::vector<uint8_t> exe(cap);
  if (uncompress(exe.data(), &cap, f + 16 + rsv, prg) != Z_OK || cap < 12) return -3;
  uint32_t e = le32(&exe[0]), ofs = le32(&exe[4]) & 0x1FFFFFF, tam = le32(&exe[8]);
  if (12ULL + tam > cap) tam = (uint32_t)(cap - 12);
  if (!temEntrada) { entrada = e; temEntrada = true; }
  if (ofs + tam > rom.size()) rom.resize(ofs + tam, 0);
  memcpy(&rom[ofs], &exe[12], tam);
  return 0;
}

int gsf_start(int rate) {
  if (rom.empty()) return -1;
  taxa = rate > 0 ? rate : 44100;
  sys = new GBASystem();
  sys->cpuIsMultiBoot = ((entrada >> 24) == 2);
  if (!CPULoadRom(sys, rom.data(), (u32)rom.size())) return -2;
  soundInit(sys, &saida);
  soundReset(sys);
  soundSetSampleRate(sys, taxa);
  CPUInit(sys);
  CPUReset(sys);
  soundSetEnable(sys, 0x30F & ~mudos);
  saida.fila.clear(); pos = 0;
  return 0;
}

// quadros estéreo 16 bits na taxa de gsf_start
int gsf_render(int16_t* buf, int frames) {
  if (!sys) return 0;
  int feitos = 0, voltas = 0;
  while (feitos < frames) {
    size_t tem = (saida.fila.size() - pos) / 2;
    if (!tem) {
      if (pos > 0) { saida.fila.clear(); pos = 0; }
      CPULoop(sys, 250000);
      if (++voltas > 4000) break;   // o jogo parou de mandar som (travou)
      continue;
    }
    size_t k = tem < (size_t)(frames - feitos) ? tem : (size_t)(frames - feitos);
    memcpy(buf + feitos * 2, &saida.fila[pos], k * 4);
    pos += k * 2; feitos += (int)k;
  }
  if (feitos < frames) memset(buf + feitos * 2, 0, (frames - feitos) * 4);
  return feitos;
}

// volume do canal (1 = normal), na mesma ordem do gsf_mute
void gsf_ganho(int i, float g) { rgSoundGanho(sys, i, g); }
// canais calados: bits 0-3 = canais de Game Boy (pulso 1, pulso 2, onda, ruído), 4 = Direct Sound A, 5 = B
void gsf_mute(int m) {
  mudos = (m & 0x0F) | ((m & 0x10) ? 0x100 : 0) | ((m & 0x20) ? 0x200 : 0);
  if (sys) soundSetEnable(sys, 0x30F & ~mudos);
}

}
