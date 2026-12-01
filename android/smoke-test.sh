#!/usr/bin/env bash
# Teste de fumaça no emulador (ou aparelho) conectado ao adb: instala o APK, abre o app, espera,
# confere que o processo continua vivo e salva logcat e screenshot em <saída>.
# Uso: android/smoke-test.sh <apk> <pasta-de-saída>
set -u

apk="$1"
out="$2"
package=app.ritmo
mkdir -p "$out"

adb wait-for-device
adb install -r -g "$apk" || exit 1
adb logcat -c
adb shell am start -W -n "$package/.MainActivity"

sleep 20

pid="$(adb shell pidof "$package" | tr -d '\r')"
adb exec-out screencap -p > "$out/screenshot.png"
adb logcat -d -v threadtime > "$out/logcat.txt"
adb logcat -d -b crash -v threadtime > "$out/logcat-crash.txt" 2>/dev/null || true

echo "--- logcat (ritmo, AndroidRuntime, DEBUG, crash) ---"
grep -E "ritmo|AndroidRuntime|DEBUG|libc|FATAL|crash|Slint|slint" "$out/logcat.txt" | tail -n 200

if [ -z "$pid" ]; then
  echo "FALHOU: o processo $package não está vivo 20 s depois de abrir"
  exit 1
fi
echo "OK: $package vivo (pid $pid)"
