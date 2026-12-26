// Registro Gamer — volume de cada canal no OpenMPT (alteracoes/openmpt-volumes.patch, soundlib/Sndmix.cpp)
#include "openmpt/all/BuildSettings.hpp"
OPENMPT_NAMESPACE_BEGIN
extern float rg_mpt_ganho[256]; extern bool rg_mpt_ganhos;
static void poe(int ch, float g) {
  if (ch < 0) { for (int i = 0; i < 256; i++) rg_mpt_ganho[i] = 1; rg_mpt_ganhos = false; return; }
  if (ch > 255) return;
  rg_mpt_ganho[ch] = g; rg_mpt_ganhos = false;
  for (int i = 0; i < 256; i++) if (rg_mpt_ganho[i] != 1.0f) rg_mpt_ganhos = true;
}
OPENMPT_NAMESPACE_END
extern "C" void rgm_mpt_gain(int ch, float g) { OPENMPT_NAMESPACE::poe(ch, g); }
