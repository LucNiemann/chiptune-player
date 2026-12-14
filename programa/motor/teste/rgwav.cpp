// Teste do motor nativo: rgwav arquivo saida.wav [faixa] [segundos]  (VGM, NSF/SPC/GBS..., SID, MOD/XM...)
#include <cstdio>
#include <cstdlib>
#include <cstring>
#include <vector>
#include <string>
extern "C" {
int rgm_vgm_open(const unsigned char*, unsigned, unsigned); unsigned rgm_vgm_render(float*, float*, unsigned); int rgm_vgm_voice_count(void);
int rgm_gme_open(const void*, long, int); int rgm_gme_start(int); int rgm_gme_render(float*, float*, int); int rgm_gme_voice_count(void);
int rgm_sid_open(const unsigned char*, unsigned, unsigned, unsigned); int rgm_sid_render(float*, float*, unsigned);
int rgm_xmp_open(void*, long, int); int rgm_xmp_render(float*, float*, int);
}
int main(int argc, char** argv) {
  if (argc < 3) { fprintf(stderr, "uso: rgwav arquivo saida.wav [faixa] [segundos]\n"); return 1; }
  FILE* f = fopen(argv[1], "rb"); if (!f) return 2;
  std::vector<unsigned char> d; unsigned char b[65536]; size_t n; while ((n = fread(b, 1, sizeof b, f)) > 0) d.insert(d.end(), b, b + n); fclose(f);
  int sub = argc > 3 ? atoi(argv[3]) : 0, secs = argc > 4 ? atoi(argv[4]) : 20, R = 44100;
  std::string e = argv[1]; e = e.substr(e.rfind('.') + 1); for (auto& c : e) c = tolower(c);
  int kind = (e == "vgm" || e == "vgz") ? 0 : (e == "sid") ? 2 : (e == "mod" || e == "xm" || e == "s3m" || e == "it") ? 3 : 1;
  int r = kind == 0 ? rgm_vgm_open(d.data(), d.size(), R) : kind == 1 ? (rgm_gme_open(d.data(), d.size(), R) || rgm_gme_start(sub)) : kind == 2 ? rgm_sid_open(d.data(), d.size(), R, sub + 1) : rgm_xmp_open((void*)d.data(), (long)d.size(), R);
  fprintf(stderr, "abrir: %d\n", r);
  std::vector<short> pcm; float L[1024], Rr[1024];
  for (int done = 0; done < secs * R; done += 1024) {
    if (kind == 0) rgm_vgm_render(L, Rr, 1024); else if (kind == 1) rgm_gme_render(L, Rr, 1024); else if (kind == 2) rgm_sid_render(L, Rr, 1024); else rgm_xmp_render(L, Rr, 1024);
    for (int i = 0; i < 1024; i++) { float a = L[i], c = Rr[i]; a = a > 1 ? 1 : a < -1 ? -1 : a; c = c > 1 ? 1 : c < -1 ? -1 : c; pcm.push_back((short)(a * 32767)); pcm.push_back((short)(c * 32767)); }
  }
  FILE* o = fopen(argv[2], "wb"); unsigned ds = pcm.size() * 2, v;
  fwrite("RIFF", 1, 4, o); v = 36 + ds; fwrite(&v, 4, 1, o); fwrite("WAVEfmt ", 1, 8, o); v = 16; fwrite(&v, 4, 1, o);
  short s1 = 1, s2 = 2; fwrite(&s1, 2, 1, o); fwrite(&s2, 2, 1, o); v = R; fwrite(&v, 4, 1, o); v = R * 4; fwrite(&v, 4, 1, o); short ba = 4, bp = 16; fwrite(&ba, 2, 1, o); fwrite(&bp, 2, 1, o);
  fwrite("data", 1, 4, o); fwrite(&ds, 4, 1, o); fwrite(pcm.data(), 2, pcm.size(), o); fclose(o);
  return 0;
}
