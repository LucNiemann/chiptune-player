// Chiptune Player (programa) — tocador de 2SF (Nintendo DS) sobre o vio2sf (DeSmuME em C, de Christopher Snowhill;
// fontes/vio2sf). Aceita os rips com estado salvo (bloco SAVE no reservado). Ordem de carga do psflib: quem chama.
// Copyright (C) 2026 Luc Niemann — SPDX-License-Identifier: GPL-3.0-or-later
#include <stdint.h>
#include <stdlib.h>
#include <string.h>
#include <zlib.h>
#include "vio2sf/state.h"

static NDS_state* nds = 0;
static uint8_t* rom = 0; static size_t romTam = 0;
static uint8_t* est = 0; static size_t estTam = 0;
static int quadros = -1, sinc = 0, clk = 0, clk9 = 0, clk7 = 0;
static uint32_t mudos = 0;
static int taxa = 44100;
static double pos = 0; // posição fracionária na saída de 44100 Hz
static int16_t ant[2], prox[2];
static int16_t fonte[1024 * 2]; static int fIdx = 0, fTot = 0;

static uint32_t le32(const uint8_t* p) { return p[0] | (p[1] << 8) | (p[2] << 16) | ((uint32_t)p[3] << 24); }

static void soltar(void) {
  if (nds) { state_deinit(nds); free(nds); nds = 0; }
  free(rom); rom = 0; romTam = 0; free(est); est = 0; estTam = 0;
}

void ds_begin(void) { soltar(); quadros = -1; sinc = clk = clk9 = clk7 = 0; }

// copia um bloco [ofs u32][tam u32][dados] para a ROM (tamanho em potência de 2) ou para o estado salvo
static int mapear(int salvo, const uint8_t* u, size_t n) {
  if (n < 8) return -1;
  uint32_t ofs = le32(u), tam = le32(u + 4);
  if (8ULL + tam > n) return -1;
  uint8_t** p = salvo ? &est : &rom; size_t* t = salvo ? &estTam : &romTam;
  size_t r = (size_t)ofs + tam;
  if (!salvo) { r -= 1; r |= r >> 1; r |= r >> 2; r |= r >> 4; r |= r >> 8; r |= r >> 16; r += 1; }
  if (!*p || *t < (size_t)ofs + tam) {
    size_t novo = *p ? (size_t)ofs + r : r;
    uint8_t* q = (uint8_t*)realloc(*p, novo + 10); if (!q) return -1;
    memset(q + (*p ? *t : 0), 0, novo + 10 - (*p ? *t : 0));
    *p = q; *t = novo;
  }
  memcpy(*p + ofs, u + 8, tam);
  return 0;
}

static int mapear_z(int salvo, const uint8_t* z, uint32_t zt, int32_t crc, int comCrc) {
  uLongf cap = 1 << 20; uint8_t* d = 0;
  for (;;) {
    uint8_t* q = (uint8_t*)realloc(d, cap); if (!q) { free(d); return -1; } d = q;
    uLongf u = cap; int r = uncompress(d, &u, z, zt);
    if (r == Z_OK) { cap = u; break; }
    if (r != Z_BUF_ERROR || cap > 0x20000000) { free(d); return -1; }
    cap *= 2;
  }
  if (comCrc && (uint32_t)crc32(crc32(0L, Z_NULL, 0), d, (uInt)cap) != (uint32_t)crc) { free(d); return -2; }
  int r = mapear(salvo, d, cap); free(d); return r;
}

static void etiquetas(const char* t, int n) {
  if (n < 5 || memcmp(t, "[TAG]", 5)) return;
  int i = 5;
  while (i < n) {
    int fim = i; while (fim < n && t[fim] != '\n') fim++;
    const char* l = t + i; int ll = fim - i; const char* ig = memchr(l, '=', ll);
    if (ig) {
      char k[48] = {0}; int kl = (int)(ig - l); while (kl > 0 && (l[kl - 1] == ' ' || l[kl - 1] == '\t')) kl--;
      if (kl > 0 && kl < 47) {
        for (int j = 0; j < kl; j++) k[j] = (l[j] >= 'A' && l[j] <= 'Z') ? l[j] + 32 : l[j];
        int v = atoi(ig + 1);
        if (!strcmp(k, "_frames")) quadros = v;
        else if (!strcmp(k, "_clockdown")) clk = v;
        else if (!strcmp(k, "_vio2sf_sync_type") || !strcmp(k, "_2sf_sync_type")) sinc = v;
        else if (!strcmp(k, "_vio2sf_arm9_clockdown_level")) clk9 = v;
        else if (!strcmp(k, "_vio2sf_arm7_clockdown_level")) clk7 = v;
      }
    }
    i = fim + 1;
  }
}

// um arquivo .2sf/.mini2sf/.2sflib inteiro (PSF versão 0x24); devolve 0 se deu certo
int ds_add_psf(const uint8_t* f, int len) {
  if (len < 16 || memcmp(f, "PSF", 3) != 0 || f[3] != 0x24) return -1;
  uint32_t rsv = le32(f + 4), prg = le32(f + 8);
  if (16ULL + rsv + prg > (unsigned)len) return -2;
  if (prg && mapear_z(0, f + 16 + rsv, prg, (int32_t)le32(f + 12), 0)) return -3;
  const uint8_t* r = f + 16; size_t p = 0;
  while (p + 12 <= rsv) {
    uint32_t tam = le32(r + p + 4), crc = le32(r + p + 8);
    if (le32(r + p) == 0x45564153) { // "SAVE"
      if (p + 12 + tam > rsv) return -4;
      if (mapear_z(1, r + p + 12, tam, (int32_t)crc, 0)) return -5; // o CRC varia entre rippers: não confere
    }
    p += 12 + tam;
  }
  etiquetas((const char*)f + 16 + rsv + prg, len - 16 - (int)rsv - (int)prg);
  return 0;
}

int ds_start(int rate) {
  if (!rom) return -1;
  nds = (NDS_state*)calloc(1, sizeof(NDS_state));
  if (!nds) return -2;
  if (state_init(nds)) { state_deinit(nds); free(nds); nds = 0; return -3; }
  nds->dwInterpolation = 4; // cúbica
  nds->dwChannelMute = mudos;
  nds->initial_frames = quadros;
  nds->sync_type = sinc;
  nds->arm9_clockdown_level = clk9 ? clk9 : clk;
  nds->arm7_clockdown_level = clk7 ? clk7 : clk;
  state_setrom(nds, rom, (u32)romTam, 0);
  state_loadstate(nds, est, (u32)estTam);
  free(est); est = 0; estTam = 0; // a ROM fica: o emulador lê dela
  taxa = rate > 0 ? rate : 44100; pos = 1.0;
  ant[0] = ant[1] = prox[0] = prox[1] = 0; fIdx = fTot = 0;
  return 0;
}

// quadros estéreo 16 bits, na taxa pedida (o vio2sf gera em 44100 Hz)
int ds_render(int16_t* buf, int frames) {
  if (!nds) return 0;
  if (taxa == 44100) { state_render(nds, buf, (unsigned)frames); return frames; }
  double passo = 44100.0 / taxa;
  for (int i = 0; i < frames; i++) {
    while (pos >= 1.0) {
      if (fIdx >= fTot) { state_render(nds, fonte, 1024); fIdx = 0; fTot = 1024; }
      ant[0] = prox[0]; ant[1] = prox[1]; prox[0] = fonte[2 * fIdx]; prox[1] = fonte[2 * fIdx + 1]; fIdx++; pos -= 1.0;
    }
    buf[2 * i] = (int16_t)(ant[0] + (prox[0] - ant[0]) * pos);
    buf[2 * i + 1] = (int16_t)(ant[1] + (prox[1] - ant[1]) * pos);
    pos += passo;
  }
  return frames;
}

// canais calados (16 canais do SPU do DS)
void ds_mute(uint32_t m) { mudos = m; if (nds) nds->dwChannelMute = m; }
void rg_ds_poe_ganho(int i, float g);   // vio2sf/SPU.cpp
void ds_ganho(int i, float g) { rg_ds_poe_ganho(i, g); }
