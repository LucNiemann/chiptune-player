// Chiptune Player (programa) — tocador de USF (Nintendo 64) sobre o lazyusf2 (Mupen64plus, de kode54/derselbst;
// fontes/lazyusf2). Ordem de carga do psflib (quem chama): _lib primeiro, a faixa depois, _lib2...
// Copyright (C) 2026 Luc Niemann — SPDX-License-Identifier: GPL-3.0-or-later
#include <stdint.h>
#include <string.h>
#include <stdlib.h>
#include "usf/usf.h"

static void* st = 0;
static int outRate = 44100, srcRate = 0, enable_compare = 0, enable_fifo = 0;
static int16_t src[2 * 1024];
static uint32_t srcN = 0, srcPos = 0;
static double frac = 0;
static int16_t last[2];

static uint32_t le32(const uint8_t* p) { return p[0] | (p[1] << 8) | (p[2] << 16) | ((uint32_t)p[3] << 24); }

void rg_usf_zera(void);   // rsp_hle/alist.c
void usf_rg_begin(void) {
  rg_usf_zera();
  if (st) { usf_shutdown(st); free(st); }
  st = malloc(usf_get_state_size());
  usf_clear(st);
  enable_compare = enable_fifo = 0; srcN = srcPos = 0; frac = 0; srcRate = 0; last[0] = last[1] = 0;
}

// um arquivo .usf/.miniusf/.usflib inteiro (PSF versão 0x21: os dados ficam na área reservada)
int usf_rg_add_psf(const uint8_t* f, int len) {
  if (!st || len < 16 || memcmp(f, "PSF", 3) != 0 || f[3] != 0x21) return -1;
  uint32_t rsv = le32(f + 4), prg = le32(f + 8);
  if (16ULL + rsv + prg > (unsigned)len) return -2;
  if (rsv && usf_upload_section(st, f + 16, rsv) < 0) return -3;
  // etiquetas que mudam a emulação
  const char* t = (const char*)f + 16 + rsv + prg; int tl = len - 16 - rsv - prg;
  if (tl > 5 && !memcmp(t, "[TAG]", 5)) {
    for (int i = 5; i < tl; i++) {
      if (tl - i > 14 && !strncmp(t + i, "_enablecompare", 14)) enable_compare = 1;
      if (tl - i > 15 && !strncmp(t + i, "_enablefifofull", 15)) enable_fifo = 1;
    }
  }
  return 0;
}

int usf_rg_start(int rate) {
  if (!st) return -1;
  outRate = rate > 0 ? rate : 44100;
  usf_set_compare(st, enable_compare);
  usf_set_fifo_full(st, enable_fifo);
  usf_set_hle_audio(st, 1);
  int32_t sr = 0;
  if (usf_render(st, 0, 0, &sr)) return -2;
  srcRate = sr > 0 ? sr : 32000;
  return 0;
}

static int enche(void) {
  int32_t sr = 0;
  if (usf_render(st, src, 1024, &sr)) return -1;
  if (sr > 0) srcRate = sr;
  srcN = 1024; srcPos = 0;
  return 1024;
}

// quadros estéreo 16 bits na taxa de usf_rg_start (o N64 manda na taxa do jogo: aqui reamostra)
int usf_rg_render(int16_t* buf, int frames) {
  if (!st) return 0;
  for (int i = 0; i < frames; i++) {
    double step = (double)srcRate / outRate;
    while (frac >= 1.0) {
      if (srcPos >= srcN && enche() < 0) { memset(buf + i * 2, 0, (frames - i) * 4); return i; }
      last[0] = src[srcPos * 2]; last[1] = src[srcPos * 2 + 1]; srcPos++; frac -= 1.0;
    }
    if (srcPos >= srcN && enche() < 0) { memset(buf + i * 2, 0, (frames - i) * 4); return i; }
    int16_t nl = src[srcPos * 2], nr = src[srcPos * 2 + 1];
    buf[i * 2] = (int16_t)(last[0] + (nl - last[0]) * frac);
    buf[i * 2 + 1] = (int16_t)(last[1] + (nr - last[1]) * frac);
    frac += step;
  }
  return frames;
}

// as vozes do N64 (rsp_hle/alist.c): até 32, na ordem em que aparecem. Volume (1 = normal), calar (volume 0) e quais já tocaram
extern float rg_usf_ganho[32]; extern uint32_t rg_usf_ganhos, rg_usf_usadas;
static float ug[32]; static uint32_t umudo = 0; static int uini = 0;
static void uAplica(void) {
  if (!uini) { uini = 1; for (int i = 0; i < 32; i++) if (!ug[i]) ug[i] = 1; }
  uint32_t b = 0;
  for (int i = 0; i < 32; i++) { float g = (umudo >> i & 1) ? 0 : ug[i]; rg_usf_ganho[i] = g; if (g != 1.0f) b |= 1u << i; }
  rg_usf_ganhos = b;
}
void usf_rg_mute(uint32_t m) { umudo = m; uAplica(); }
void usf_rg_ganho(int i, float g) { if (i < 0 || i > 31) return; if (!uini) uAplica(); ug[i] = g; uAplica(); }
uint32_t usf_rg_usadas(void) { return rg_usf_usadas; }
