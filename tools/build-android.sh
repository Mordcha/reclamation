#!/usr/bin/env bash
# Cross-build the Rust core for Android and pack a sideload APK.
# The APK is signed with a local throwaway key (password spike-sideload).
# It is not a Play Store certificate.
set -euo pipefail
ROOT="$(cd "$(dirname "$0")/.." && pwd)"
NDK="${ANDROID_NDK_HOME:-/opt/android/ndk/27.2.12479018}"
SDK="${ANDROID_HOME:-/opt/android}"
PRE="$NDK/toolchains/llvm/prebuilt/linux-x86_64/bin"
export ANDROID_HOME="$SDK"
export ANDROID_SDK_ROOT="$SDK"
export PATH="$PRE:$SDK/platform-tools:$SDK/cmdline-tools/latest/bin:$PATH"

cc_env() {
  local triple="$1" api="$2"
  local clang="$PRE/${triple}${api}-clang"
  local upper
  upper="$(echo "$triple" | tr 'a-z-' 'A-Z_')"
  export "CC_${triple//-/_}=$clang"
  export "AR_${triple//-/_}=$PRE/llvm-ar"
  export "CARGO_TARGET_${upper}_LINKER=$clang"
}

cc_env aarch64-linux-android 24
cc_env x86_64-linux-android 24

cd "$ROOT"
cargo build -p reclamation-ffi --release --target aarch64-linux-android --target x86_64-linux-android

JNI="$ROOT/android/app/src/main/jniLibs"
mkdir -p "$JNI/arm64-v8a" "$JNI/x86_64"
cp -f "$ROOT/target/aarch64-linux-android/release/libreclamation_core.so" "$JNI/arm64-v8a/"
cp -f "$ROOT/target/x86_64-linux-android/release/libreclamation_core.so" "$JNI/x86_64/"

ASSETS="$ROOT/android/app/src/main/assets"
mkdir -p "$ASSETS"
cp -f "$ROOT/ui/index.html" "$ROOT/ui/app.css" "$ROOT/ui/app.js" "$ASSETS/"
cp -f "$ROOT/fixtures/usgs-topo-sample.mbtiles" "$ASSETS/map.mbtiles"

mkdir -p "$ROOT/dist"
KEYSTORE="${SPIKE_KEYSTORE:-$ROOT/dist/sideload.keystore}"
if [[ ! -f "$KEYSTORE" ]]; then
  keytool -genkeypair -keystore "$KEYSTORE" -storepass spike-sideload -keypass spike-sideload \
    -alias spike -keyalg RSA -keysize 2048 -validity 3650 \
    -dname "CN=Reclamation Spike, OU=Spike, O=Local, L=Local, ST=NA, C=US"
fi
export SPIKE_KEYSTORE="$KEYSTORE"

if [[ ! -x /opt/gradle/gradle-8.10.2/bin/gradle ]]; then
  curl -fsSL -o /tmp/gradle-8.10.2-bin.zip https://services.gradle.org/distributions/gradle-8.10.2-bin.zip
  sudo mkdir -p /opt/gradle
  sudo unzip -q -o /tmp/gradle-8.10.2-bin.zip -d /opt/gradle
  sudo chown -R "$(id -u)":"$(id -g)" /opt/gradle
fi
printf 'sdk.dir=%s\n' "$SDK" > "$ROOT/android/local.properties"
(cd "$ROOT/android" && /opt/gradle/gradle-8.10.2/bin/gradle --no-daemon assembleRelease)
cp -f "$ROOT/android/app/build/outputs/apk/release/app-release.apk" "$ROOT/dist/reclamation-spike.apk"
ls -lh "$ROOT/dist/reclamation-spike.apk" "$JNI/arm64-v8a/libreclamation_core.so" "$JNI/x86_64/libreclamation_core.so"
