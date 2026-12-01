#!/usr/bin/env bash
#
# Gera o APK de debug do Ritmo (arm64-v8a e x86_64).
#
#   1. cargo-ndk compila o crate `ritmo` (cdylib, libritmo.so) para as duas ABIs e copia
#      as bibliotecas para android/app/src/main/jniLibs/<abi>/.
#   2. O Gradle empacota o APK com essas bibliotecas e com o módulo Kotlin.
#
# Uso:
#   android/build-apk.sh              # Rust + APK
#   android/build-apk.sh --skip-rust  # só o Gradle (mudou só Kotlin, manifest ou res)
#
# Saída: android/app/build/outputs/apk/debug/app-debug.apk
#
# Pré-requisitos (nada disso é instalado por este script):
#   - Android SDK com a plataforma android-35 e Build Tools 36.0.0 (o AGP 9.5 exige Build Tools 36).
#     Defina ANDROID_HOME (ou ANDROID_SDK_ROOT) apontando para ele.
#   - Android NDK r30 (30.0.16248370) ou mais novo. Com o r28 ou o r29 o APK compila, mas o
#     app fecha ao abrir: o Skia pré-compilado precisa de std::__ndk1::__hash_memory, que a
#     libc++ do r28 e do r29 não tem (docs/arquitetura/android.md). Defina ANDROID_NDK_HOME apontando para a pasta do NDK.
#   - JDK 17 ou superior (exigência do AGP 9.5).
#   - Rust 1.95 ou superior com os alvos do Android:
#       rustup target add aarch64-linux-android x86_64-linux-android
#   - cargo-ndk:  cargo install cargo-ndk --locked
#   - Wrapper do Gradle. O jar binário não está no repositório; gere uma vez, com um Gradle 9.x
#     instalado (ou via SDKMAN):
#       cd android && gradle wrapper --gradle-version 9.9.3 \
#         --gradle-distribution-sha256-sum 4f2135b741f272acc88c168a52202a0a63fceee0cd61ee753da79694cd2b1e4b
#     Isso cria gradlew, gradlew.bat e gradle/wrapper/gradle-wrapper.jar.
#
# O build do Gradle baixa o AGP e o Kotlin Gradle plugin dos repositórios Maven. O app em si
# não tem dependências nem rede.

set -euo pipefail

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
REPO_ROOT="$(cd "${SCRIPT_DIR}/.." && pwd)"
ANDROID_DIR="${REPO_ROOT}/android"

# Manter igual a abiFilters em app/build.gradle.kts (PROVISÓRIO) e a minSdk.
ABIS=(arm64-v8a x86_64)
RUST_TARGETS=(aarch64-linux-android x86_64-linux-android)
MIN_SDK=26
JNILIBS_DIR="android/app/src/main/jniLibs"

die() {
    echo "erro: $*" >&2
    exit 1
}

usage() {
    # Imprime o cabeçalho de comentários, que documenta uso e pré-requisitos.
    awk 'NR > 1 && /^set -euo/ { exit } NR > 1 { sub(/^# ?/, ""); print }' "${BASH_SOURCE[0]}"
}

SKIP_RUST=0
for arg in "$@"; do
    case "${arg}" in
        --skip-rust) SKIP_RUST=1 ;;
        -h | --help)
            usage
            exit 0
            ;;
        *) die "argumento desconhecido: ${arg} (use --help)" ;;
    esac
done

# --- Verificações ---------------------------------------------------------------------------

# O Gradle lê ANDROID_HOME; ANDROID_SDK_ROOT é o nome antigo da mesma coisa.
export ANDROID_HOME="${ANDROID_HOME:-${ANDROID_SDK_ROOT:-}}"
[[ -n "${ANDROID_HOME}" ]] || die "ANDROID_HOME não definido (aponte para o Android SDK)."
[[ -d "${ANDROID_HOME}" ]] || die "ANDROID_HOME não existe: ${ANDROID_HOME}"

[[ -f "${ANDROID_DIR}/gradlew" ]] ||
    die "android/gradlew não existe. Gere o wrapper: cd android && gradle wrapper --gradle-version 9.9.3 (ver o cabeçalho deste script)."

command -v java >/dev/null || die "java não encontrado (JDK 17 ou superior)."
JAVA_VERSION="$(java -version 2>&1 | awk -F'"' '/version/ { print $2; exit }')"
JAVA_MAJOR="${JAVA_VERSION%%.*}"
[[ "${JAVA_MAJOR}" =~ ^[0-9]+$ ]] || die "não consegui ler a versão do java: ${JAVA_VERSION}"
((JAVA_MAJOR >= 17)) || die "JDK ${JAVA_VERSION} é antigo demais; o AGP 9.5 exige 17 ou superior."

if ((SKIP_RUST == 0)); then
    [[ -n "${ANDROID_NDK_HOME:-}" ]] || die "ANDROID_NDK_HOME não definido (aponte para a pasta do NDK)."
    [[ -d "${ANDROID_NDK_HOME}" ]] || die "ANDROID_NDK_HOME não existe: ${ANDROID_NDK_HOME}"

    command -v cargo >/dev/null || die "cargo não encontrado (instale o Rust 1.95 ou superior)."
    cargo ndk --version >/dev/null 2>&1 || die "cargo-ndk não encontrado: cargo install cargo-ndk --locked"

    # O build.rs do backend Android do Slint compila Java contra o android.jar. Sem ANDROID_JAR
    # ele procura a plataforma de ANDROID_PLATFORM (o --platform 26 do cargo-ndk), que em geral
    # não está instalada. Usar a do compileSdk (docs/arquitetura/android.md, "Build no CI").
    export ANDROID_JAR="${ANDROID_JAR:-${ANDROID_HOME}/platforms/android-35/android.jar}"
    [[ -f "${ANDROID_JAR}" ]] || die "android.jar não existe: ${ANDROID_JAR} (instale a plataforma android-35)."

    if command -v rustup >/dev/null; then
        installed="$(rustup target list --installed)"
        for target in "${RUST_TARGETS[@]}"; do
            grep -qx "${target}" <<<"${installed}" ||
                die "alvo Rust ausente: rustup target add ${target}"
        done
    else
        echo "aviso: rustup não encontrado; não verifiquei os alvos ${RUST_TARGETS[*]}." >&2
    fi
fi

# --- Rust -> jniLibs ------------------------------------------------------------------------

if ((SKIP_RUST == 0)); then
    cd "${REPO_ROOT}"
    ndk_args=()
    for abi in "${ABIS[@]}"; do
        ndk_args+=(-t "${abi}")
    done
    # --platform alinha o nível de API do NDK ao minSdk. --lib evita compilar o binário de
    # desktop (crates/ritmo/src/main.rs), que não serve para nada no Android.
    echo "==> cargo ndk (${ABIS[*]}) -> ${JNILIBS_DIR}"
    cargo ndk "${ndk_args[@]}" --platform "${MIN_SDK}" -o "${JNILIBS_DIR}" build -p ritmo --lib --release
fi

# --- Gradle ---------------------------------------------------------------------------------

for abi in "${ABIS[@]}"; do
    [[ -f "${REPO_ROOT}/${JNILIBS_DIR}/${abi}/libritmo.so" ]] ||
        die "${JNILIBS_DIR}/${abi}/libritmo.so não existe; rode sem --skip-rust."
done

cd "${ANDROID_DIR}"
echo "==> gradlew assembleDebug"
./gradlew assembleDebug

echo "==> APK: ${ANDROID_DIR}/app/build/outputs/apk/debug/app-debug.apk"
