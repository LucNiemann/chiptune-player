/* Chiptune Player (programa) — conversao de texto do libvgm sem iconv (o Android nao tem).
   As tags do VGM (GD3) sao UTF-16LE; GYM usa CP1252; S98 usa Shift-JIS (CP932), que aqui
   passa como esta quando nao e ASCII puro (o player le as tags tambem pelo lado da interface). */
#include <stdlib.h>
#include <string.h>
#include "utils/StrUtils.h"
struct _codepage_conversion { int from; };
enum { CP_UTF16LE = 1, CP_1252, CP_OTHER };
static const unsigned short W1252[32] = { 0x20AC,0x81,0x201A,0x0192,0x201E,0x2026,0x2020,0x2021,0x02C6,0x2030,0x0160,0x2039,0x0152,0x8D,0x017D,0x8F,
  0x90,0x2018,0x2019,0x201C,0x201D,0x2022,0x2013,0x2014,0x02DC,0x2122,0x0161,0x203A,0x0153,0x9D,0x017E,0x0178 };
UINT8 CPConv_Init(CPCONV** retCPC, const char* cpFrom, const char* cpTo) {
  CPCONV* c = (CPCONV*)calloc(1, sizeof(CPCONV)); if (!c) return 0xFF;
  (void)cpTo;
  c->from = !strcmp(cpFrom, "UTF-16LE") ? CP_UTF16LE : !strcmp(cpFrom, "CP1252") ? CP_1252 : CP_OTHER;
  *retCPC = c; return 0;
}
void CPConv_Deinit(CPCONV* cpc) { free(cpc); }
static size_t put(char* o, unsigned long u) {
  if (u < 0x80) { o[0] = (char)u; return 1; }
  if (u < 0x800) { o[0] = (char)(0xC0 | u >> 6); o[1] = (char)(0x80 | (u & 0x3F)); return 2; }
  if (u < 0x10000) { o[0] = (char)(0xE0 | u >> 12); o[1] = (char)(0x80 | (u >> 6 & 0x3F)); o[2] = (char)(0x80 | (u & 0x3F)); return 3; }
  o[0] = (char)(0xF0 | u >> 18); o[1] = (char)(0x80 | (u >> 12 & 0x3F)); o[2] = (char)(0x80 | (u >> 6 & 0x3F)); o[3] = (char)(0x80 | (u & 0x3F)); return 4;
}
UINT8 CPConv_StrConvert(CPCONV* cpc, size_t* outSize, char** outStr, size_t inSize, const char* inStr) {
  const unsigned char* in = (const unsigned char*)inStr; size_t n = 0, i;
  char* o;
  if (!inSize) { if (cpc->from == CP_UTF16LE) { while (in[inSize] || in[inSize + 1]) inSize += 2; } else inSize = strlen(inStr); }
  if (!inSize) { if (outSize) *outSize = 0; return 0; }
  o = (char*)malloc(inSize * 3 + 4); if (!o) return 0xFF;
  if (cpc->from == CP_UTF16LE) {
    for (i = 0; i + 1 < inSize; i += 2) {
      unsigned long u = in[i] | in[i + 1] << 8;
      if (u >= 0xD800 && u < 0xDC00 && i + 3 < inSize) { unsigned long l = in[i + 2] | in[i + 3] << 8;
        if (l >= 0xDC00 && l < 0xE000) { u = 0x10000 + ((u - 0xD800) << 10) + (l - 0xDC00); i += 2; } }
      n += put(o + n, u);
    }
  } else if (cpc->from == CP_1252) {
    for (i = 0; i < inSize; i++) { unsigned long u = in[i]; if (u >= 0x80 && u < 0xA0) u = W1252[u - 0x80]; n += put(o + n, u); }
  } else { memcpy(o, in, inSize); n = inSize; }
  o[n] = 0;
  if (*outStr) {   /* buffer de quem chamou: copia o que couber */
    size_t cap = outSize ? *outSize : 0, k = n < cap ? n : cap;
    memcpy(*outStr, o, k); free(o); if (outSize) *outSize = k; return k < n ? 0x10 : 0;
  }
  *outStr = o; if (outSize) *outSize = n; return 0;
}
