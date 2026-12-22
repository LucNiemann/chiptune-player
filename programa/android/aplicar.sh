#!/bin/sh
# Chiptune Player (programa para Android) — completa o projeto que o "tauri android init" gera:
# serviço de som em primeiro plano, permissões, Android 8+ e a assinatura do APK (keystore.properties).
# Uso: sh programa/android/aplicar.sh programa/src-tauri/gen/android
set -e
AQUI=$(cd "$(dirname "$0")" && pwd)
G="$1"
K="$G/app/src/main/java/io/github/lucniemann/chiptuneplayer"
mkdir -p "$K"
cp "$AQUI/MainActivity.kt" "$AQUI/TocandoService.kt" "$AQUI/Arquivos.kt" "$K/"
python3 - "$G" <<'PY'
import re, sys, os
g = sys.argv[1]
m = os.path.join(g, 'app/src/main/AndroidManifest.xml')
s = open(m).read()
perms = ['android.permission.FOREGROUND_SERVICE', 'android.permission.FOREGROUND_SERVICE_MEDIA_PLAYBACK',
         'android.permission.POST_NOTIFICATIONS', 'android.permission.WAKE_LOCK', 'android.permission.INTERNET',
         'android.permission.MANAGE_EXTERNAL_STORAGE', 'android.permission.READ_EXTERNAL_STORAGE', 'android.permission.WRITE_EXTERNAL_STORAGE']
# versão da Play Store: sem "todos os arquivos"; ler/gravar pelo caminho só até o Android 10 (salvar em Download)
loja = os.environ.get('RG_LOJA') == '1'
if loja: perms = [p for p in perms if 'MANAGE_EXTERNAL' not in p]
for p in perms:
    ate = ' android:maxSdkVersion="29"' if loja and 'EXTERNAL_STORAGE' in p else ''
    if p not in s: s = s.replace('<application', '<uses-permission android:name="%s"%s />\n    <application' % (p, ate), 1)
if 'TocandoService' not in s:
    s = s.replace('</application>', '    <service android:name=".TocandoService" android:exported="false" android:foregroundServiceType="mediaPlayback" />\n    </application>', 1)
# Android 10: arquivos pelo caminho, como antes (do 11 em diante vale o "acesso a todos os arquivos")
if 'requestLegacyExternalStorage' not in s: s = s.replace('<application', '<application android:requestLegacyExternalStorage="true"', 1)
open(m, 'w').write(s)
b = os.path.join(g, 'app/build.gradle.kts')
s = open(b).read()
s = re.sub(r'minSdk\s*=\s*\d+', 'minSdk = 26', s)
if 'keystore.properties' not in s:
    for imp in ('import java.util.Properties', 'import java.io.FileInputStream'):
        if imp not in s: s = imp + '\n' + s
    s = s.replace('android {', '''android {
    signingConfigs {
        create("release") {
            val kp = Properties()
            val kf = rootProject.file("keystore.properties")
            if (kf.exists()) {
                kp.load(FileInputStream(kf))
                storeFile = file(kp["storeFile"] as String)
                storePassword = kp["storePassword"] as String
                keyAlias = kp["keyAlias"] as String
                keyPassword = kp["keyPassword"] as String
            }
        }
    }''', 1)
    s = re.sub(r'(getByName\("release"\)\s*\{)', r'\1\n            if (rootProject.file("keystore.properties").exists()) signingConfig = signingConfigs.getByName("release")', s, 1)
open(b, 'w').write(s)
# Android 15: o programa não desenha por baixo da barra do relógio e da barra de navegação
import glob, shutil
tv = os.path.join(g, 'app/src/main/res/values/themes.xml')
if os.path.exists(tv):
    t = open(tv).read()
    v35 = os.path.join(g, 'app/src/main/res/values-v35'); os.makedirs(v35, exist_ok=True)
    t35 = re.sub(r'(<style [^>]*>)', r'\1\n        <item name="android:windowOptOutEdgeToEdgeEnforcement">true</item>', t, count=1)
    open(os.path.join(v35, 'themes.xml'), 'w').write(t35)
# ícone do Chiptune Player (o chip com o play), gerado por "tauri icon" em src-tauri/icons/android
ic = os.path.join(os.path.dirname(os.path.abspath(g)), '..', 'icons', 'android')
ic = os.path.normpath(os.path.join(g, '..', '..', 'icons', 'android'))
if os.path.isdir(ic):
    for d in os.listdir(ic):
        dst = os.path.join(g, 'app/src/main/res', d); os.makedirs(dst, exist_ok=True)
        for f in os.listdir(os.path.join(ic, d)): shutil.copy(os.path.join(ic, d, f), os.path.join(dst, f))
    print('android: ícone copiado')
# capa animada da notificação: os 12 quadros do site (player/art/chip-N.webp) vão em assets/rg_chip/N.webp (em res/ o R8 tirava)
art = os.path.normpath(os.path.join(g, '..', '..', '..', '..', 'player', 'art'))
dn = os.path.join(g, 'app/src/main/assets/rg_chip'); os.makedirs(dn, exist_ok=True)
n = 0
for i in range(1, 13):
    f = os.path.join(art, 'chip-%d.webp' % i)
    if os.path.exists(f): shutil.copy(f, os.path.join(dn, '%d.webp' % i)); n += 1
print('android: capa animada,', n, 'quadros')
print('android: projeto completado')
PY
