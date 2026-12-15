// Chiptune Player (programa) — tocador de PSF (PlayStation) sobre o Highly Experimental (Neill Corlett, GPLv3, he/,
// da versão do player Cog). Mesma ordem de carga do psflib: _lib primeiro, a faixa depois, _lib2... (quem chama).
// Copyright (C) 2026 Luc Niemann — SPDX-License-Identifier: GPL-3.0-or-later
#include <stdint.h>
#include <string.h>
#include <stdlib.h>
#include <zlib.h>
#include "he/emuconfig.h"
#include "he/psx.h"
#include "he/iop.h"
#include "he/r3000.h"
#include "he/bios.h"
#include "he/hebios_z.h"

#ifdef _MSC_VER
#define strncasecmp _strnicmp
#else
#include <strings.h>
#endif

void rg_psx_spu(const unsigned char* ram, uint32 a, uint16 d) { (void)ram; (void)a; (void)d; }   // gancho do Tracker (aqui sem uso)
double rg_spu_samples = 0;            // relógio das escritas (usado na importação do Tracker)
unsigned rg_voice_mask = 0xFFFFFF;    // vozes do SPU que podem tocar (KEY ON das caladas não passa)
void psx_rg_mute(unsigned caladas) { rg_voice_mask = ~caladas & 0xFFFFFF; }

static unsigned char* bios = 0;
static void* psx = 0;
static int ref = 0, refTag = 0, primeiro = 1, outRate = 44100, compat = 0;
static int16_t src[2 * 2048];
static uint32_t srcN = 0, srcPos = 0;
static double frac = 0;
static int16_t last[2];
static uint8_t* secoes[16]; static int secTam[16]; static int nSec = 0;

static uint32_t le32(const uint8_t* p) { return p[0] | (p[1] << 8) | (p[2] << 16) | ((uint32_t)p[3] << 24); }

int psx_rg_begin(void) {
  if (!bios) {
    uLongf n = HEBIOS_RAW;
    bios = (unsigned char*)malloc(HEBIOS_RAW);
    if (!bios || uncompress(bios, &n, hebios_z, sizeof hebios_z) != Z_OK) return -1;
    bios_set_image(bios, HEBIOS_RAW);
    if (psx_init()) return -2;
  }
  if (psx) free(psx);
  psx = malloc(psx_get_state_size(1));
  psx_clear_state(psx, 1);
  ref = 0; refTag = 0; primeiro = 1; srcN = srcPos = 0; frac = 0; last[0] = last[1] = 0;
  for (int i = 0; i < nSec; i++) free(secoes[i]);
  nSec = 0;
  return 0;
}

static int carrega(const uint8_t* b, int len) {
  if (len < 0x800) return -4;
  uint32_t addr = le32(b + 0x18) & 0x1FFFFF, size = len - 0x800;
  if (addr < 0x10000 || size > 0x1F0000 || addr + size > 0x200000) return -5;
  void* iop = psx_get_iop_state(psx);
  iop_upload_to_ram(iop, addr, b + 0x800, size);
  if (!ref) {
    if (!strncasecmp((const char*)b + 113, "Japan", 5)) ref = 60;
    else if (!strncasecmp((const char*)b + 113, "Europe", 6)) ref = 50;
    else if (!strncasecmp((const char*)b + 113, "North America", 13)) ref = 60;
  }
  if (primeiro) {
    void* cpu = iop_get_r3000_state(iop);
    r3000_setreg(cpu, R3000_REG_PC, le32(b + 0x10));
    r3000_setreg(cpu, R3000_REG_GEN + 29, le32(b + 0x30));
    primeiro = 0;
  }
  return 0;
}

// um arquivo .psf/.minipsf/.psflib inteiro (cabeçalho PSF versão 1); devolve 0 se deu certo
int psx_rg_add_psf(const uint8_t* f, int len) {
  if (!psx || len < 16 || memcmp(f, "PSF", 3) != 0 || f[3] != 0x01) return -1;
  uint32_t rsv = le32(f + 4), prg = le32(f + 8);
  if (16ULL + rsv + prg > (unsigned)len) return -2;
  // etiqueta _refresh (50/60 Hz) manda mais que a região do executável: Crash Team Racing usa a lib europeia com
  // _refresh=60 e, sem respeitar a etiqueta, o driver do jogo roda a 50 Hz (como o player do site e o foo_psf fazem)
  {
    size_t fim = 16 + (size_t)rsv + prg;
    if (fim + 5 <= (size_t)len && !memcmp(f + fim, "[TAG]", 5)) {
      const char* t = (const char*)f + fim + 5; size_t n = len - fim - 5;
      for (size_t i = 0; i + 9 <= n; i++) {
        if ((i == 0 || t[i - 1] == '\n') && !strncasecmp(t + i, "_refresh=", 9)) {
          int v = 0; size_t k = i + 9;
          while (k < n && t[k] == ' ') k++;
          while (k < n && t[k] >= '0' && t[k] <= '9') v = v * 10 + (t[k++] - '0');
          if (v == 50 || v == 60) refTag = v;
        }
      }
    }
  }
  if (!prg) return 0;
  uLongf cap = 0x200800;
  uint8_t* exe = (uint8_t*)malloc(cap);
  if (uncompress(exe, &cap, f + 16 + rsv, prg) != Z_OK) { free(exe); return -3; }
  int r = carrega(exe, (int)cap);
  if (nSec < 16) { secoes[nSec] = exe; secTam[nSec] = (int)cap; nSec++; } else free(exe);
  return r;
}

int psx_rg_start(int rate) {
  if (!psx) return -1;
  outRate = rate > 0 ? rate : 44100;
  if (refTag) psx_set_refresh(psx, refTag); else if (ref) psx_set_refresh(psx, ref);
  iop_set_compat(psx_get_iop_state(psx), compat);
  srcN = srcPos = 0; frac = 0;
  return 0;
}

static int erros = 0;
static int enche(void) {
  unsigned n = 1024;
  int rc = psx_execute(psx, 0x7FFFFFFF, src, &n, 0);
  if (rc < 0) {
    // o emulador parou: recomeça no modo amigável (como o player do site e o Cog fazem)
    if (compat != 2 && erros++ < 2) {
      compat = 2; psx_clear_state(psx, 1); primeiro = 1;
      for (int i = 0; i < nSec; i++) carrega(secoes[i], secTam[i]);
      psx_rg_start(outRate);
      return 0;
    }
    return -1;
  }
  srcN = n; srcPos = 0;
  return (int)n;
}

// quadros estéreo 16 bits na taxa de psx_rg_start (o SPU do PlayStation sai a 44100 Hz)
int psx_rg_render(int16_t* buf, int frames) {
  if (!psx) return 0;
  double step = 44100.0 / outRate;
  for (int i = 0; i < frames; i++) {
    while (frac >= 1.0) {
      int k = 0;
      while (srcPos >= srcN && k++ < 8) if (enche() < 0) { memset(buf + i * 2, 0, (frames - i) * 4); return i; }
      if (srcPos >= srcN) { memset(buf + i * 2, 0, (frames - i) * 4); return i; }
      last[0] = src[srcPos * 2]; last[1] = src[srcPos * 2 + 1]; srcPos++; frac -= 1.0;
    }
    { int k = 0; while (srcPos >= srcN && k++ < 8) if (enche() < 0) break; }
    int16_t nl = srcPos < srcN ? src[srcPos * 2] : last[0], nr = srcPos < srcN ? src[srcPos * 2 + 1] : last[1];
    buf[i * 2] = (int16_t)(last[0] + (nl - last[0]) * frac);
    buf[i * 2 + 1] = (int16_t)(last[1] + (nr - last[1]) * frac);
    frac += step;
  }
  return frames;
}
