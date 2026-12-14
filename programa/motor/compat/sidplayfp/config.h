/* Chiptune Player (programa) — config.h do libsidplayfp 2.16.1 para Windows, Linux e Android
   (no lugar do gerado pelo ./configure). */
#define HAVE_CXX11 1
#define HAVE_CXX14 1
#define HAVE_CXX17 1
#define HAVE_CXX20 1
#define HAVE_STDINT_H 1
#define HAVE_INTTYPES_H 1
#define HAVE_STDIO_H 1
#define HAVE_STDLIB_H 1
#define HAVE_STRING_H 1
#define HAVE_SYS_STAT_H 1
#define HAVE_SYS_TYPES_H 1
#ifndef _WIN32
#  define HAVE_STRCASECMP 1
#  define HAVE_STRNCASECMP 1
#  define HAVE_STRINGS_H 1
#  define HAVE_UNISTD_H 1
#  define HAVE_PTHREAD 1
#  define HAVE_PTHREAD_H 1
#else
#  define HAVE_MSWINDOWS 1
#endif
#if defined(__GNUC__) || defined(__clang__)
#  define HAVE_BUILTIN_EXPECT 1
#endif
#define HAVE_LOG1P 1
#define PACKAGE "libsidplayfp"
#define PACKAGE_NAME "libsidplayfp"
#define PACKAGE_STRING "libsidplayfp 2.16.1"
#define PACKAGE_TARNAME "libsidplayfp"
#define PACKAGE_BUGREPORT ""
#define PACKAGE_URL "https://github.com/libsidplayfp/libsidplayfp/"
#define PACKAGE_VERSION "2.16.1"
#define VERSION "2.16.1"
#define SIZEOF_INT 4
#define SIZEOF_SHORT 2
