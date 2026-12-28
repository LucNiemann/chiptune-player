# Chiptune Player (programa) — motor de som nativo (o mesmo rg-motor do player web, compilado em C/C++)
# VGM/VGZ/GYM/S98/DRO (libvgm), SPC/NSF/NSFE/GBS/AY/HES (Game Music Emu), MOD/S3M/XM/IT (libxmp),
# SID/MUS (libsidplayfp + reSIDfp), MDX (mdxmini), V2M (Farbrausch V2), MIDI (FluidLite) e KSS (libkss, no rgx).
# As bibliotecas ficam em libs/ (baixar.sh). As ligações (ligacoes/) são do Registro Gamer.
cmake_minimum_required(VERSION 3.16)
project(rgmotor C CXX)
set(CMAKE_POSITION_INDEPENDENT_CODE ON)
set(CMAKE_C_STANDARD 99)
if(NOT CMAKE_BUILD_TYPE)
  set(CMAKE_BUILD_TYPE Release)
endif()
set(L ${CMAKE_CURRENT_SOURCE_DIR}/libs)
set(C ${CMAKE_CURRENT_SOURCE_DIR}/compat)
set(G ${CMAKE_CURRENT_SOURCE_DIR}/gerado)
set(LG ${CMAKE_CURRENT_SOURCE_DIR}/ligacoes)
if(MSVC)
  add_compile_options(/W0 /utf-8 /MP)
  add_compile_definitions(_CRT_SECURE_NO_WARNINGS _USE_MATH_DEFINES NOMINMAX)
else()
  add_compile_options(-w)
endif()

# ── zlib (para .vgz) ──
file(GLOB ZSRC ${L}/zlib/adler32.c ${L}/zlib/crc32.c ${L}/zlib/deflate.c ${L}/zlib/infback.c ${L}/zlib/inffast.c
  ${L}/zlib/inflate.c ${L}/zlib/inftrees.c ${L}/zlib/trees.c ${L}/zlib/zutil.c ${L}/zlib/compress.c ${L}/zlib/uncompr.c
  ${L}/zlib/gzclose.c ${L}/zlib/gzlib.c ${L}/zlib/gzread.c ${L}/zlib/gzwrite.c)
add_library(rg_z STATIC ${ZSRC})
target_include_directories(rg_z PUBLIC ${L}/zlib)
if(NOT WIN32)
  target_compile_definitions(rg_z PRIVATE HAVE_UNISTD_H)
endif()

# ── libvgm ──
set(V ${L}/libvgm)
file(GLOB VSRC ${V}/emu/*.c ${V}/emu/cores/*.c ${V}/player/*.c ${V}/player/*.cpp)
list(FILTER VSRC EXCLUDE REGEX "(_inc\\.c|scsplfo\\.c)$")
list(APPEND VSRC ${V}/emu/cores/ymfmintf.cpp ${V}/emu/cores/ymfm/ymfm_opz.cpp
  ${V}/utils/DataLoader.c ${V}/utils/MemoryLoader.c ${C}/cpconv.c ${LG}/rgm_vgm.cpp)
if(WIN32)
  list(APPEND VSRC ${V}/utils/OSMutex_Win.c)
else()
  list(APPEND VSRC ${V}/utils/OSMutex_POSIX.c)
endif()
add_library(rg_vgm STATIC ${VSRC})
target_include_directories(rg_vgm PRIVATE ${C} ${V} ${L}/zlib)
target_compile_definitions(rg_vgm PRIVATE NDEBUG VGM_LITTLE_ENDIAN HAVE_STDINT_H)
set_source_files_properties(${V}/emu/cores/ymfmintf.cpp ${V}/emu/cores/ymfm/ymfm_opz.cpp PROPERTIES COMPILE_OPTIONS "$<$<CXX_COMPILER_ID:MSVC>:/std:c++14>")
target_link_libraries(rg_vgm PRIVATE rg_z)
set_target_properties(rg_vgm PROPERTIES CXX_STANDARD 14)

# ── Game Music Emu ──
set(GME_BUILD_SHARED OFF CACHE BOOL "" FORCE)
set(GME_BUILD_STATIC ON CACHE BOOL "" FORCE)
set(GME_ZLIB OFF CACHE BOOL "" FORCE)
set(GME_BUILD_TESTING OFF CACHE BOOL "" FORCE)
set(GME_BUILD_EXAMPLES OFF CACHE BOOL "" FORCE)
foreach(o VGM GYM KSS SAP SP2)
  set(USE_GME_${o} OFF CACHE BOOL "" FORCE)
endforeach()
set(GME_SPC_ISOLATED_ECHO_BUFFER ON CACHE BOOL "" FORCE)
add_subdirectory(${L}/game-music-emu ${CMAKE_BINARY_DIR}/gme EXCLUDE_FROM_ALL)
add_library(rg_gme STATIC ${LG}/rgm_gme.c)
target_include_directories(rg_gme PRIVATE ${C} ${L}/game-music-emu/gme)
target_link_libraries(rg_gme PUBLIC gme_static)

# ── libxmp ──
set(BUILD_SHARED OFF CACHE BOOL "" FORCE)
set(BUILD_STATIC ON CACHE BOOL "" FORCE)
set(WITH_UNIT_TESTS OFF CACHE BOOL "" FORCE)
add_subdirectory(${L}/libxmp ${CMAKE_BINARY_DIR}/xmp EXCLUDE_FROM_ALL)
add_library(rg_xmp STATIC ${LG}/rgm_xmp.c)
target_include_directories(rg_xmp PRIVATE ${C} ${L}/libxmp/include)
target_compile_definitions(rg_xmp PRIVATE LIBXMP_STATIC)
target_link_libraries(rg_xmp PUBLIC xmp_static)

# ── libopenmpt (OpenMPT Devs, BSD): o que o libxmp não abre — MO3 (samples em MP3/OGG: minimp3 e stb_vorbis, que
# vêm no próprio OpenMPT) e AMS, C67, M15, MMS, NST, PLM, SFX, STP... A ligação é a mesma do libxmp (rgm_xmp.c) ──
set(OM ${L}/openmpt)
file(GLOB OMSRC ${OM}/common/*.cpp ${OM}/soundlib/*.cpp ${OM}/soundlib/plugins/*.cpp ${OM}/soundlib/plugins/dmo/*.cpp ${OM}/sounddsp/*.cpp
  ${OM}/libopenmpt/libopenmpt_c.cpp ${OM}/libopenmpt/libopenmpt_cxx.cpp ${OM}/libopenmpt/libopenmpt_impl.cpp ${OM}/libopenmpt/libopenmpt_ext_impl.cpp
  ${OM}/include/minimp3/minimp3.c ${OM}/include/stb_vorbis/stb_vorbis.c)
add_library(rg_mpt STATIC ${OMSRC} ${LG}/rgm_mpt.cpp)
target_include_directories(rg_mpt PRIVATE ${OM} ${OM}/src ${OM}/common ${OM}/include)
target_compile_definitions(rg_mpt PRIVATE LIBOPENMPT_BUILD MPT_WITH_MINIMP3 MPT_WITH_STBVORBIS NDEBUG)
set_target_properties(rg_mpt PROPERTIES CXX_STANDARD 17 CXX_STANDARD_REQUIRED ON)
if(MSVC)
  target_compile_options(rg_mpt PRIVATE /bigobj /permissive- /Zc:__cplusplus)
endif()
target_include_directories(rg_xmp PRIVATE ${OM})
target_compile_definitions(rg_xmp PRIVATE RGM_COM_OPENMPT)
target_link_libraries(rg_xmp PUBLIC rg_mpt)

# ── mdxmini (com a alteração para calar vozes) ──
set(MX ${L}/mdxmini/src)
add_library(rg_mdx STATIC ${MX}/mdx2151.c ${MX}/mdxfile.c ${MX}/mdxmini.c ${MX}/mdxmml_ym2151.c ${MX}/pcm8.c
  ${MX}/pdxfile.c ${MX}/ym2151.c ${LG}/rgm_mdx.c)
target_include_directories(rg_mdx PRIVATE ${C} ${MX})
if(MSVC)
  target_compile_definitions(rg_mdx PRIVATE strcasecmp=_stricmp strncasecmp=_strnicmp)
endif()

# ── V2 (Farbrausch) ──
set(V2 ${L}/v2m-player/src)
add_library(rg_v2m STATIC ${V2}/ronan.cpp ${V2}/sounddef.cpp ${V2}/synth_core.cpp ${V2}/v2mconv.cpp ${V2}/v2mplayer.cpp ${LG}/rgm_v2m.cpp)
target_include_directories(rg_v2m PRIVATE ${C} ${V2})
target_compile_definitions(rg_v2m PRIVATE RONAN)

# ── libsidplayfp + reSIDfp ──
set(SP ${L}/libsidplayfp/src)
set(RF ${SP}/builders/residfp-builder/residfp)
set(SPSRC
  ${SP}/EventScheduler.cpp ${SP}/mixer.cpp ${SP}/player.cpp ${SP}/psiddrv.cpp ${SP}/reloc65.cpp ${SP}/sidemu.cpp
  ${SP}/simpleMixer.cpp ${SP}/c64/c64.cpp ${SP}/c64/mmu.cpp ${SP}/c64/CIA/SerialPort.cpp ${SP}/c64/CIA/interrupt.cpp
  ${SP}/c64/CIA/mos652x.cpp ${SP}/c64/CIA/timer.cpp ${SP}/c64/CIA/tod.cpp ${SP}/c64/CPU/mos6510.cpp
  ${SP}/c64/VIC_II/mos656x.cpp ${SP}/sidplayfp/SidConfig.cpp ${SP}/sidplayfp/SidInfo.cpp ${SP}/sidplayfp/SidTune.cpp
  ${SP}/sidplayfp/SidTuneInfo.cpp ${SP}/sidplayfp/sidbuilder.cpp ${SP}/sidplayfp/sidplayfp.cpp ${SP}/sidtune/MUS.cpp
  ${SP}/sidtune/PSID.cpp ${SP}/sidtune/SidTuneBase.cpp ${SP}/sidtune/SidTuneTools.cpp ${SP}/sidtune/p00.cpp
  ${SP}/sidtune/prg.cpp ${SP}/utils/MD5/MD5.cpp ${SP}/utils/md5Factory.cpp
  ${SP}/builders/residfp-builder/residfp-builder.cpp ${SP}/builders/residfp-builder/residfp-emu.cpp
  ${RF}/Dac.cpp ${RF}/EnvelopeGenerator.cpp ${RF}/ExternalFilter.cpp ${RF}/Filter.cpp ${RF}/Filter6581.cpp
  ${RF}/Filter8580.cpp ${RF}/FilterModelConfig.cpp ${RF}/FilterModelConfig6581.cpp ${RF}/FilterModelConfig8580.cpp
  ${RF}/Integrator6581.cpp ${RF}/Integrator8580.cpp ${RF}/OpAmp.cpp ${RF}/SID.cpp ${RF}/Spline.cpp
  ${RF}/WaveformCalculator.cpp ${RF}/WaveformGenerator.cpp ${RF}/resample/SincResampler.cpp ${RF}/version.cc
  ${LG}/rgm_sid.cpp)
add_library(rg_sid STATIC ${SPSRC})
# gerado/: o que o ./configure e o montador xa65 produziriam (driver do PSID, player do MUS, versão)
target_include_directories(rg_sid PRIVATE ${C} ${C}/sidplayfp ${G}/sidplayfp ${G}/sidplayfp/residfp ${G}/sidplayfp/sidtune ${SP} ${SP}/builders/residfp-builder ${RF})
target_compile_definitions(rg_sid PRIVATE HAVE_CONFIG_H)
set_target_properties(rg_sid PROPERTIES CXX_STANDARD 20)

# ── FluidLite (MIDI) ──
set(FLUIDLITE_BUILD_SHARED OFF CACHE BOOL "" FORCE)
set(FLUIDLITE_BUILD_STATIC ON CACHE BOOL "" FORCE)
set(ENABLE_SF3 OFF CACHE BOOL "" FORCE)
add_subdirectory(${L}/FluidLite ${CMAKE_BINARY_DIR}/fluidlite EXCLUDE_FROM_ALL)
add_library(rg_midi STATIC ${LG}/rgm_midi.c)
target_include_directories(rg_midi PRIVATE ${C} ${L}/FluidLite/include ${L}/FluidLite/src ${CMAKE_BINARY_DIR}/fluidlite)
target_link_libraries(rg_midi PUBLIC fluidlite-static)

# ── formatos PSF: SSF (Saturn: Highly Theoretical), SNSF (SNES: snsf9x/Snes9x), PSF (PlayStation: Highly Experimental) ──
# fontes em fontes/ (as mesmas do player web, com as mudanças do Registro Gamer marcadas no código)
set(FO ${CMAKE_CURRENT_SOURCE_DIR}/fontes)
# (o mesmo Highly Theoretical toca o DSF do Dreamcast: AICA + ARM7, ht/dcsound.c e ht/arm.c; rgdsf.c)
add_library(rg_ssf STATIC ${FO}/rgssf.c ${FO}/rgdsf.c ${FO}/ht/satsound.c ${FO}/ht/dcsound.c ${FO}/ht/arm.c ${FO}/ht/yam.c ${FO}/ht/c68k/c68k.c ${FO}/ht/c68k/c68kexec.c)
target_include_directories(rg_ssf PRIVATE ${FO} ${FO}/ht ${L}/zlib)
target_compile_definitions(rg_ssf PRIVATE EMU_COMPILE EMU_LITTLE_ENDIAN NDEBUG C68K_NO_JUMP_TABLE)
set(SN ${FO}/snsf9x)
add_library(rg_snsf STATIC ${FO}/rgsnsf.cpp ${SN}/SNESSystem.cpp ${SN}/snes9x/cpu.cpp ${SN}/snes9x/cpuexec.cpp ${SN}/snes9x/cpuops.cpp
  ${SN}/snes9x/dma.cpp ${SN}/snes9x/globals.cpp ${SN}/snes9x/memmap.cpp ${SN}/snes9x/ppu.cpp ${SN}/snes9x/sdd1.cpp ${SN}/snes9x/sa1.cpp
  ${SN}/snes9x/apu/apu.cpp ${SN}/snes9x/apu/SNES_SPC.cpp ${SN}/snes9x/apu/SNES_SPC_misc.cpp ${SN}/snes9x/apu/SNES_SPC_state.cpp
  ${SN}/snes9x/apu/SPC_DSP.cpp ${SN}/snes9x/apu/SPC_Filter.cpp)
target_include_directories(rg_snsf PRIVATE ${SN} ${SN}/snes9x ${SN}/snes9x/apu ${L}/zlib)
target_compile_definitions(rg_snsf PRIVATE NDEBUG HAVE_STDINT_H BLARGG_LITTLE_ENDIAN=1)
set_target_properties(rg_snsf PROPERTIES CXX_STANDARD 11)   # o Snes9x usa 'register' (proibido do C++17 em diante)
file(GLOB HESRC ${FO}/he/*.c)
add_library(rg_psx STATIC ${FO}/rgpsx.c ${HESRC})
target_include_directories(rg_psx PRIVATE ${FO} ${FO}/he ${L}/zlib)
target_compile_definitions(rg_psx PRIVATE EMU_COMPILE EMU_LITTLE_ENDIAN NDEBUG)
if("$ENV{RG_LOJA}" STREQUAL "1")   # versão da Play Store: sem a BIOS do PlayStation 2 (o PS1 usa a OpenBIOS, livre)
  target_compile_definitions(rg_psx PRIVATE RG_SEM_BIOS)
endif()

# ── GSF (Game Boy Advance): viogsf (VBA-M, de kode54) ──
set(VG ${FO}/viogsf/vbam)
add_library(rg_gsf STATIC ${FO}/rggsf.cpp ${VG}/apu/Multi_Buffer.cpp ${VG}/apu/Gb_Oscs.cpp ${VG}/apu/Gb_Apu.cpp ${VG}/apu/Effects_Buffer.cpp
  ${VG}/apu/Blip_Buffer.cpp ${VG}/gba/Sound.cpp ${VG}/gba/GBA.cpp ${VG}/gba/GBA-thumb.cpp ${VG}/gba/GBA-arm.cpp ${VG}/gba/bios.cpp)
target_include_directories(rg_gsf PRIVATE ${FO}/viogsf ${VG} ${L}/zlib)
target_compile_definitions(rg_gsf PRIVATE NDEBUG)
set_target_properties(rg_gsf PROPERTIES CXX_STANDARD 11)

# ── USF (Nintendo 64): lazyusf2 (Mupen64plus, de kode54/derselbst), só o interpretador (funciona em qualquer processador) ──
set(LU ${FO}/lazyusf2)
file(GLOB LUSRC ${LU}/ai/*.c ${LU}/api/*.c ${LU}/debugger/*.c ${LU}/main/*.c ${LU}/memory/*.c ${LU}/pi/*.c ${LU}/r4300/*.c
  ${LU}/rdp/*.c ${LU}/ri/*.c ${LU}/rsp/*.c ${LU}/rsp_hle/*.c ${LU}/rsp_lle/*.c ${LU}/si/*.c ${LU}/usf/*.c ${LU}/vi/*.c)
list(FILTER LUSRC EXCLUDE REGEX "(bench|main_lle|dbg_print|disassemble_rsp)\\.c$")
add_library(rg_usf STATIC ${FO}/rgusf.c ${LUSRC})
target_include_directories(rg_usf PRIVATE ${LU} ${FO} ${L}/zlib)
# o vio2sf (2SF) também tem resampler_* e bit_array_* (outras versões): os do USF ganham nomes próprios
target_compile_definitions(rg_usf PRIVATE NDEBUG bit_array_clear=lu_bit_array_clear bit_array_clear_range=lu_bit_array_clear_range bit_array_create=lu_bit_array_create bit_array_destroy=lu_bit_array_destroy bit_array_dup=lu_bit_array_dup bit_array_mask=lu_bit_array_mask bit_array_merge=lu_bit_array_merge bit_array_reset=lu_bit_array_reset bit_array_set=lu_bit_array_set bit_array_set_range=lu_bit_array_set_range bit_array_test=lu_bit_array_test bit_array_test_range=lu_bit_array_test_range resampler_clear=lu_resampler_clear resampler_create=lu_resampler_create resampler_delete=lu_resampler_delete resampler_dup=lu_resampler_dup resampler_dup_inplace=lu_resampler_dup_inplace resampler_get_free_count=lu_resampler_get_free_count resampler_get_sample=lu_resampler_get_sample resampler_get_sample_count=lu_resampler_get_sample_count resampler_ready=lu_resampler_ready resampler_remove_sample=lu_resampler_remove_sample resampler_set_rate=lu_resampler_set_rate resampler_write_sample=lu_resampler_write_sample)
if(MSVC)
  target_compile_definitions(rg_usf PRIVATE _CRT_SECURE_NO_WARNINGS WIN32)   # o Mupen64Plus espera WIN32 (o CMake via cargo não define)
endif()

# ── 2SF (Nintendo DS): vio2sf (DeSmuME em C, de Christopher Snowhill), aceita rips com estado salvo ──
file(GLOB DSSRC ${FO}/vio2sf/*.c ${FO}/vio2sf/*.cpp)
add_library(rg_ds STATIC ${FO}/rg2sf.c ${DSSRC})
target_include_directories(rg_ds PRIVATE ${FO}/vio2sf ${FO} ${L}/zlib)
target_compile_definitions(rg_ds PRIVATE NDEBUG)

# ── NCSF (Nintendo DS, Nitro Composer): SSEQPlayer do in_xsf (Naram Qashat, a partir do FeOS Sound System) ──
file(GLOB NCSRC ${FO}/ncsf/*.cpp)
add_library(rg_ncsf STATIC ${FO}/rgncsf.cpp ${NCSRC})
target_include_directories(rg_ncsf PRIVATE ${FO}/ncsf ${FO} ${L}/zlib)
target_compile_definitions(rg_ncsf PRIVATE NDEBUG)
set_target_properties(rg_ncsf PROPERTIES CXX_STANDARD 17)

# ── QSF (Capcom QSound): Highly Quixotic (Neill Corlett / kode54) ──
file(GLOB HQSRC ${FO}/hq/*.c)
add_library(rg_qsf STATIC ${FO}/rgqsf.c ${HQSRC})
target_include_directories(rg_qsf PRIVATE ${FO} ${FO}/hq ${L}/zlib)
target_compile_definitions(rg_qsf PRIVATE EMU_COMPILE EMU_LITTLE_ENDIAN NDEBUG)

# ── rgx: AdLib (AdPlug), AY/YM e SNDH (AtariAudio, ayumi, pt3player), PMD (pmdmini), HVL/AHX, PxTone, Organya, klystrack ──
set(RX ${FO}/rgx)
file(GLOB RXA ${RX}/adplug/*.cpp ${RX}/adplug/*.c)
list(FILTER RXA EXCLUDE REGEX "(realopl|analopl)\\.cpp$")
file(GLOB RXSRC ${RX}/binio/*.cpp ${RX}/atari/*.cpp ${RX}/atari/external/*.cpp ${RX}/atari/external/Musashi/*.cpp ${RX}/pxtone/*.cpp
  ${RX}/pmd/fmgen/*.cpp ${RX}/smaf/*.cpp ${RX}/pmd/pmdwin/*.cpp ${RX}/pt3/*.c ${RX}/klys/snd/*.c ${RX}/wsr/*.c ${RX}/wsr/nec/nec.c ${RX}/cbm/*.c ${RX}/z80/*.c ${RX}/sv/*.c)
add_library(rg_rgx STATIC ${RX}/rgx.cpp ${RX}/rgy.cpp ${RX}/rgy_tfmx.cpp ${RX}/rgn.cpp ${RXA} ${RXSRC} ${RX}/hvl/replay.c ${RX}/hvl/hvl_rg.c ${RX}/organya/organya.c ${RX}/pmd/pmdmini.c ${RX}/klys/lib/ksnd.c)
target_include_directories(rg_rgx PRIVATE ${RX} ${RX}/adplug ${RX}/binio ${RX}/atari ${RX}/atari/external ${RX}/atari/external/Musashi ${RX}/pxtone
  ${RX}/pxtone/stb_vorbis ${RX}/pmd ${RX}/pmd/pmdwin ${RX}/pmd/fmgen ${RX}/klys/sdl ${RX}/klys/snd ${RX}/klys)
target_compile_definitions(rg_rgx PRIVATE NDEBUG pxINCLUDE_OGGVORBIS pxINCLUDE_OGGVORBIS_STB NOSDL_MIXER)
if(NOT MSVC)
  target_compile_definitions(rg_rgx PRIVATE stricmp=strcasecmp)
else()
  # PMD: as estruturas dos arquivos (P86, PPS, PZI) são empacotadas; no MSVC, empacota tudo nesses arquivos
  file(GLOB RXPMD ${RX}/pmd/fmgen/*.cpp ${RX}/pmd/pmdwin/*.cpp)
  set_source_files_properties(${RXPMD} PROPERTIES COMPILE_OPTIONS "/Zp1")
  target_compile_definitions(rg_rgx PRIVATE _CRT_SECURE_NO_WARNINGS _CRT_NONSTDC_NO_DEPRECATE)
endif()
set_target_properties(rg_rgx PROPERTIES CXX_STANDARD 17)

# ── KSS (MSX, Master System, Game Gear): libkss + emu2149/emu2212/emu2413/emu8950/emu76489/kmz80, dentro do rgx ──
# (sem os drivers MGS/MuSICA/MPK/OPX, que têm licença à parte: EXCLUDE_DRIVER_ALL)
set(KS ${L}/libkss)
file(GLOB KSRC ${KS}/src/*.c ${KS}/src/kss/*.c ${KS}/src/vm/*.c ${KS}/src/rconv/*.c ${KS}/src/filters/*.c
  ${KS}/modules/emu2149/emu2149.c ${KS}/modules/emu2212/emu2212.c ${KS}/modules/emu2413/emu2413.c ${KS}/modules/emu8950/emu8950.c
  ${KS}/modules/emu8950/emuadpcm.c ${KS}/modules/emu76489/emu76489.c ${KS}/modules/kmz80/kmdmg.c ${KS}/modules/kmz80/kmevent.c
  ${KS}/modules/kmz80/kmr800.c ${KS}/modules/kmz80/kmz80.c ${KS}/modules/kmz80/kmz80c.c ${KS}/modules/kmz80/kmz80t.c)
list(FILTER KSRC EXCLUDE REGEX "kss2vgm\\.c$")
add_library(rg_kss STATIC ${KSRC})
target_include_directories(rg_kss PUBLIC ${KS}/src ${KS}/modules ${KS}/modules/emu76489 ${KS}/modules/emu2149 ${KS}/modules/emu2212
  ${KS}/modules/emu2413 ${KS}/modules/emu8950 ${KS}/modules/kmz80)
target_compile_definitions(rg_kss PRIVATE EXCLUDE_DRIVER_ALL)
# o Game Music Emu também traz o emu2413 (OPLL_*, outra versão): o do libkss ganha prefixo próprio para não colidir
target_compile_definitions(rg_kss PRIVATE OPLL_RateConv_delete=kss_OPLL_RateConv_delete OPLL_RateConv_getData=kss_OPLL_RateConv_getData OPLL_RateConv_new=kss_OPLL_RateConv_new OPLL_RateConv_putData=kss_OPLL_RateConv_putData OPLL_RateConv_reset=kss_OPLL_RateConv_reset OPLL_calc=kss_OPLL_calc OPLL_calcStereo=kss_OPLL_calcStereo OPLL_copyPatch=kss_OPLL_copyPatch OPLL_delete=kss_OPLL_delete OPLL_dumpToPatch=kss_OPLL_dumpToPatch OPLL_forceRefresh=kss_OPLL_forceRefresh OPLL_getDefaultPatch=kss_OPLL_getDefaultPatch OPLL_new=kss_OPLL_new OPLL_patchToDump=kss_OPLL_patchToDump OPLL_reset=kss_OPLL_reset OPLL_resetPatch=kss_OPLL_resetPatch OPLL_setChipType=kss_OPLL_setChipType OPLL_setMask=kss_OPLL_setMask OPLL_setPan=kss_OPLL_setPan OPLL_setPanFine=kss_OPLL_setPanFine OPLL_setPatch=kss_OPLL_setPatch OPLL_setQuality=kss_OPLL_setQuality OPLL_setRate=kss_OPLL_setRate OPLL_toggleMask=kss_OPLL_toggleMask OPLL_writeIO=kss_OPLL_writeIO OPLL_writeReg=kss_OPLL_writeReg)
target_link_libraries(rg_rgx PRIVATE rg_kss)
target_compile_definitions(rg_rgx PRIVATE RGX_COM_KSS RGX_COM_RGY)

# ── nuade (Daniel Collin, MIT): os formatos do Amiga que o UADE toca, um tocador em C para cada um. Os tocadores que entram
# estão em nuade_players.c (nuade_lista.sh: os seis sem licença declarada ficam de fora) ──
set(NU ${L}/nuade)
file(STRINGS ${RX}/nuade_players.c NUL REGEX "&nuade_player_")
file(GLOB NUSRC ${NU}/src/*.c)
foreach(x IN LISTS NUL)
  string(REGEX REPLACE ".*&nuade_player_([a-z0-9_]+),.*" "\\1" x "${x}")
  file(GLOB NUP ${NU}/players/${x}/*.c)
  list(APPEND NUSRC ${NUP})
endforeach()
add_library(rg_nuade STATIC ${NUSRC} ${RX}/nuade_players.c)
target_include_directories(rg_nuade PUBLIC ${NU}/include ${NU}/src)
set_target_properties(rg_nuade PROPERTIES C_STANDARD 11 C_STANDARD_REQUIRED ON)
if(MSVC)
  target_compile_options(rg_nuade PRIVATE /utf-8)
  target_compile_definitions(rg_nuade PRIVATE _CRT_SECURE_NO_WARNINGS)
endif()

# ── TFMX (Chris Huelsbeck, Jochen Hippel): libtfmxaudiodecoder (Michael Schwendt, GPL 2+) ──
set(TF ${L}/tfmx/src)
file(GLOB TFSRC ${TF}/*.cpp ${TF}/Chris/*.cpp ${TF}/Chris/DNS/*.cpp ${TF}/Jochen/*.cpp)
add_library(rg_tfmx STATIC ${TFSRC})
target_include_directories(rg_tfmx PUBLIC ${TF} PRIVATE ${TF}/Chris ${TF}/Chris/DNS ${TF}/Jochen)
set_target_properties(rg_tfmx PROPERTIES CXX_STANDARD 17)
if(MSVC)   # o código usa and/or/not, que o MSVC só aceita no modo padrão
  target_compile_options(rg_tfmx PRIVATE /permissive- /utf-8 /FIiso646.h)
  target_compile_definitions(rg_tfmx PRIVATE NOMINMAX _CRT_SECURE_NO_WARNINGS)
endif()
target_link_libraries(rg_rgx PRIVATE rg_nuade rg_tfmx)

# ── FMP (98fmplayer, BSD de 2 cláusulas) e PreTracker (Chris Hodges e Daniel Collin, MIT) ──
set(RN ${RX}/rgn)
file(GLOB RNSRC ${RN}/fmp/common/*.c ${RN}/fmp/fmdriver/*.c ${RN}/fmp/libopna/*.c ${RN}/prt/*.c)
add_library(rg_rgn STATIC ${RNSRC})
target_include_directories(rg_rgn PRIVATE ${RN} ${RN}/fmp ${RN}/prt)
target_compile_definitions(rg_rgn PRIVATE NDEBUG pmd_init=fmp_pmd_init)   # (o pmdmini também tem um pmd_init)
set_target_properties(rg_rgn PROPERTIES C_STANDARD 11 C_STANDARD_REQUIRED ON)
# ── SC68 (Atari ST e Amiga): sc68, de Benjamin Gerard (GPL 3 ou posterior) ──
set(S8 ${RN}/sc68)
file(GLOB S8SRC ${S8}/file68/src/*.c ${S8}/unice68/*.c ${S8}/libsc68/dial68/*.c ${S8}/libsc68/src/*.c)
list(APPEND S8SRC ${RN}/sc68_mapa.c ${S8}/sc68-libc/basename.c)
foreach(x emu68 error68 getea68 inst68 ioplug68 lines68 mem68)
  list(APPEND S8SRC ${S8}/libsc68/emu68/${x}.c)
endforeach()
foreach(x io68 mfpemul mfp_io mwemul mw_io paulaemul paula_io shifter_io ymemul ym_blep ym_dump ym_envel ym_io ym_puls)
  list(APPEND S8SRC ${S8}/libsc68/io68/${x}.c)
endforeach()
add_library(rg_sc68 STATIC ${S8SRC})
target_include_directories(rg_sc68 PRIVATE ${S8} ${S8}/libsc68 ${S8}/file68 ${S8}/file68/sc68 ${S8}/unice68 ${S8}/sc68-libc ${S8}/libsc68/sc68 ${S8}/libsc68/emu68)
target_compile_definitions(rg_sc68 PRIVATE NDEBUG INT68_BITS=64 HAVE_STDINT_H HAVE_CONFIG_H)
set_target_properties(rg_sc68 PROPERTIES C_STANDARD 11)
if(MSVC)
  target_compile_options(rg_sc68 PRIVATE /FIstdint.h)
  target_compile_definitions(rg_sc68 PRIVATE _CRT_SECURE_NO_WARNINGS _CRT_NONSTDC_NO_DEPRECATE)
else()
  target_compile_options(rg_sc68 PRIVATE -include stdint.h)
endif()
target_link_libraries(rg_rgx PRIVATE rg_rgn rg_sc68)
set_source_files_properties(${RX}/rgn.cpp PROPERTIES INCLUDE_DIRECTORIES "${RN}/fmp;${S8}/libsc68;${S8}/file68")   # (só nele: o sc68 tem um config.h)
target_include_directories(rg_rgx PRIVATE ${L}/libxmp/include)   # Magnetic Fields Packer: o libxmp
target_compile_definitions(rg_rgx PRIVATE RGY_COM_XMP LIBXMP_STATIC)

# ── SAP (Atari 8 bits, POKEY): ASAP, de Piotr Fusik (GPLv2+, fontes/asap.c gerado do asap.fu) ──
add_library(rg_sap STATIC ${FO}/asap.c)
target_include_directories(rg_sap PRIVATE ${FO})

# ── tudo junto ──
add_library(rgmotor INTERFACE)
target_link_libraries(rgmotor INTERFACE rg_vgm rg_gme rg_xmp rg_mdx rg_v2m rg_sid rg_midi rg_ssf rg_snsf rg_psx rg_sap rg_gsf rg_z)

# teste: renderiza uma música em WAV (rgwav arquivo saida.wav [faixa] [segundos])
add_executable(rgwav teste/rgwav.cpp)
target_include_directories(rgwav PRIVATE ${C})
target_link_libraries(rgwav PRIVATE rgmotor)

# alvo que compila todas as bibliotecas (o build.rs do programa liga os .a/.lib que saem daqui)
add_custom_target(rgmotor_todas ALL DEPENDS rg_vgm rg_gme rg_xmp rg_mdx rg_v2m rg_sid rg_midi rg_ssf rg_snsf rg_psx rg_sap rg_gsf rg_usf rg_ds rg_qsf rg_ncsf rg_rgx rg_nuade rg_tfmx rg_rgn rg_sc68 rg_kss rg_mpt rg_z gme_static xmp_static fluidlite-static)
