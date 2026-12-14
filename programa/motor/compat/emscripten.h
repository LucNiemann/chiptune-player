/* Programa nativo: as ligacoes do rg-motor foram escritas para o Emscripten; aqui as funcoes so precisam ser visiveis. */
#ifndef RG_EMSCRIPTEN_COMPAT_H
#define RG_EMSCRIPTEN_COMPAT_H
#if defined(_WIN32)
#  define EMSCRIPTEN_KEEPALIVE
#else
#  define EMSCRIPTEN_KEEPALIVE __attribute__((visibility("default")))
#endif
#endif
