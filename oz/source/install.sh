#!/usr/bin/env bash
# Oz installer — builds every Oz component in place. Linux and macOS.
set -uo pipefail
OZ="$(cd "$(dirname "$0")" && pwd)"
V="$OZ/vendor"; E="$OZ/envs"; B="$OZ/bin"; LOG="$OZ/logs"
mkdir -p "$E" "$B" "$LOG"
ok(){ printf '  \033[32m✔\033[0m %s\n' "$1"; echo "$1=ok" >>"$LOG/status"; }
bad(){ printf '  \033[31m✘\033[0m %s (see logs/%s.log)\n' "$1" "$1"; echo "$1=fail" >>"$LOG/status"; }
: >"$LOG/status"

echo "== Oz: checking toolchain"
OS="$(uname -s)"
if [ "$OS" = "Darwin" ]; then
  command -v brew >/dev/null || { echo "Install Homebrew first: https://brew.sh"; exit 1; }
  brew install -q libpcap perl node git tor >/dev/null 2>&1 || true
  brew install -q --cask google-earth-pro >"$LOG/earth.log" 2>&1 || true
  brew install -q --cask maltego >"$LOG/maltego.log" 2>&1 || true
elif command -v apt-get >/dev/null; then
  SUDO=""; [ "$(id -u)" = 0 ] || SUDO=sudo
  $SUDO apt-get update -qq && $SUDO apt-get install -y -qq build-essential libpcap-dev libssl-dev libffi-dev libxml2-dev libxslt1-dev perl nodejs npm git curl tor >/dev/null
  if [ ! -x /opt/google/earth/pro/googleearth ]; then curl -sfL --retry 3 -o /tmp/oz_earth.deb https://dl.google.com/dl/earth/client/current/google-earth-pro-stable_current_amd64.deb && $SUDO apt-get install -y -qq /tmp/oz_earth.deb >"$LOG/earth.log" 2>&1; rm -f /tmp/oz_earth.deb; fi
fi
command -v uv >/dev/null || { curl -LsSf https://astral.sh/uv/install.sh | sh; export PATH="$HOME/.local/bin:$PATH"; }
uv python install 3.11 3.13 3.14 >/dev/null 2>&1
export SETUPTOOLS_SCM_PRETEND_VERSION=0.0.0

pyenv(){ # name python-version pip-args...
  local n="$1" py="$2"; shift 2
  uv venv -q --allow-existing -p "$py" "$E/$n" >"$LOG/$n.log" 2>&1 &&
  VIRTUAL_ENV="$E/$n" uv pip install "$@" >>"$LOG/$n.log" 2>&1 && ok "$n" || bad "$n"
}

echo "== Oz: fetching engines at their pinned versions (engines.lock)"
mkdir -p "$V"
while read -r n r sha; do
  case "$n" in ""|\#*) continue;; esac
  d="$V/$n"
  [ -f "$d/.oz-pinned" ] && [ "$(cat "$d/.oz-pinned")" = "$sha" ] && continue
  rm -rf "$d" && mkdir -p "$d"
  ( cd "$d" && git init -q && git remote add origin "https://github.com/$r.git" \
      && git fetch -q --depth 1 origin "$sha" && git checkout -q FETCH_HEAD && rm -rf .git ) >"$LOG/fetch-$n.log" 2>&1 \
    && echo "$sha" >"$d/.oz-pinned" && ok "$n@${sha:0:7}" || bad "fetch-$n"
done <"$OZ/engines.lock"

echo "== Oz: native builds"
( cd "$V/masscan" && make -j4 ) >"$LOG/masscan.log" 2>&1 && ok masscan || bad masscan
if [ -x "$V/nmap/nmap" ]; then ok nmap; else
( cd "$V/nmap" && ./configure --without-zenmap --without-ndiff --with-libpcap=included \
    --with-libpcre=included --with-liblua=included --without-nmap-update && make -j4 ) \
    >"$LOG/nmap.log" 2>&1 && ok nmap || bad nmap; fi
perl "$V/exiftool/exiftool" -ver >"$LOG/exiftool.log" 2>&1 && ok exiftool || bad exiftool

echo "== Oz: python components (isolated environments)"
pyenv harvester 3.14 "$V/theHarvester"
pyenv spiderfoot 3.11 -r "$V/spiderfoot/requirements.txt"
pyenv recon      3.13 -r "$V/recon-ng/REQUIREMENTS"
pyenv metagoofil 3.13 -r "$V/metagoofil/requirements.txt"
pyenv onion      3.13 "$V/OnionSearch"
pyenv zoomeye    3.13 "$V/ZoomEye-python"
pyenv archiver   3.12 "$V/auto-archiver"
pyenv octosuite  3.13 "$V/octosuite"
pyenv edgar      3.13 "$V/EDGAR"
pyenv reach      3.13 "$V/Agent-Reach"
pyenv telepathy  3.11 "$V/Telepathy-Community"
pyenv core       3.13 "$V/shodan-python" "$V/censys-python" \
  "$V/sentinelhub-py" "$V/planet-client-python" "$V/w3w-python-wrapper" \
  "$V/FlightRadarAPI/python" "$V/SDK/Python" requests websockets pillow "setuptools<81"

echo "== Oz: web components"
( cd "$V/OSINT-Framework" && npm ci --silent ) >"$LOG/framework.log" 2>&1 && ok framework || bad framework
# Worldview needs Node 24: Oz keeps its own copy in runtime/node24 (no change to the system's Node).
NODE_V=$(curl -sf https://nodejs.org/dist/index.json | python3 -c "import json,sys;print([x['version'] for x in json.load(sys.stdin) if x['version'].startswith('v24.')][0])" 2>/dev/null)
case "$(uname -s)-$(uname -m)" in Darwin-arm64) NP=darwin-arm64;; Darwin-*) NP=darwin-x64;; Linux-aarch64) NP=linux-arm64;; *) NP=linux-x64;; esac
if [ -n "$NODE_V" ] && [ ! -x "$OZ/runtime/node24/bin/node" ]; then
  mkdir -p "$OZ/runtime" && curl -sfL --retry 3 "https://nodejs.org/dist/$NODE_V/node-$NODE_V-$NP.tar.gz" | tar xz -C "$OZ/runtime" \
    && ln -sfn "$OZ/runtime/node-$NODE_V-$NP" "$OZ/runtime/node24"
fi
if [ ! -d "$V/worldview/build" ] && [ ! -d "$V/worldview/web/build" ]; then
  ( cd "$V/worldview" && export PATH="$OZ/runtime/node24/bin:$PATH" && npm install --no-audit --no-fund && npm run build ) >"$LOG/worldview.log" 2>&1
fi
# The development build leaves name placeholders; fill them in.
[ -d "$V/worldview/web/build" ] && grep -rlE "@(OFFICIAL_)?NAME@" "$V/worldview/web" --include=*.html --include=*.js --include=*.json 2>/dev/null \
  | xargs -I{} perl -pi -e 's/\@OFFICIAL_NAME\@/NASA Worldview/g; s/\@NAME\@/Worldview/g' "{}" 2>/dev/null
( [ -d "$V/worldview/build" ] || [ -d "$V/worldview/web/build" ] ) && ok worldview || bad worldview

echo "== Oz: reverse engineering + industrial network map"
ARCH="$(uname -m)"; case "$ARCH" in arm64|aarch64) AZ=aarch64;; *) AZ=x64;; esac
[ "$OS" = "Darwin" ] && AZOS=macos || AZOS=linux
mkdir -p "$OZ/runtime"
# GRASSMARLIN needs Java 8 with JavaFX (Azul Zulu FX build), Ant, and three libraries (already in vendor/).
if [ ! -x "$OZ/runtime/jdk8fx/bin/java" ]; then
  U=$(curl -s "https://api.azul.com/metadata/v1/zulu/packages/?java_version=8&os=$AZOS&arch=$AZ&java_package_type=jdk&javafx_bundled=true&archive_type=tar.gz&latest=true&release_status=ga" | python3 -c "import json,sys;print(json.load(sys.stdin)[0]['download_url'])" 2>/dev/null)
  if [ -n "$U" ]; then
    curl -sL "$U" -o /tmp/oz_jdk8fx.tgz && tar xzf /tmp/oz_jdk8fx.tgz -C "$OZ/runtime" && rm /tmp/oz_jdk8fx.tgz
    J=$(find "$OZ/runtime" -path "*zulu*" -name java -path "*/bin/*" -type f | grep -v jre | head -1)
    [ -n "$J" ] && ln -sfn "$(dirname "$(dirname "$J")")" "$OZ/runtime/jdk8fx"
  fi
fi
if [ "$OS" = "Darwin" ]; then brew install -q ant >/dev/null 2>&1; else command -v ant >/dev/null || $SUDO apt-get install -y -qq ant >/dev/null; fi
GM="$V/GRASSMARLIN/GM3/lib"
# fetch a jar: try every mirror, several rounds, and keep it only if it is a real jar
jar() { f="$GM/$1.jar"; shift
  unzip -tqq "$f" >/dev/null 2>&1 && return 0
  for round in 1 2 3; do for u in "$@"; do
    curl -sfL --retry 3 --retry-delay 2 --max-time 180 -o "$f.part" "$u" && unzip -tqq "$f.part" >/dev/null 2>&1 && mv "$f.part" "$f" && return 0
  done; sleep $((round*3)); done; rm -f "$f.part"; return 1; }
M1=https://repo1.maven.org/maven2; M2=https://repo.maven.apache.org/maven2; M3=https://maven-central.storage-download.googleapis.com/maven2
GMOK=1
jar antlr-4.5-complete https://www.antlr.org/download/antlr-4.5-complete.jar $M1/org/antlr/antlr4/4.5/antlr4-4.5.jar $M2/org/antlr/antlr4/4.5/antlr4-4.5.jar || GMOK=0
jar commons-io-2.4 $M1/commons-io/commons-io/2.4/commons-io-2.4.jar $M2/commons-io/commons-io/2.4/commons-io-2.4.jar $M3/commons-io/commons-io/2.4/commons-io-2.4.jar || GMOK=0
jar commons-lang3-3.3.2 $M1/org/apache/commons/commons-lang3/3.3.2/commons-lang3-3.3.2.jar $M2/org/apache/commons/commons-lang3/3.3.2/commons-lang3-3.3.2.jar $M3/org/apache/commons/commons-lang3/3.3.2/commons-lang3-3.3.2.jar || GMOK=0
if [ "$GMOK" = 1 ]; then
  ( cd "$V/GRASSMARLIN/GM3" && env -u JAVA_TOOL_OPTIONS -u _JAVA_OPTIONS JAVA_HOME="$OZ/runtime/jdk8fx" PATH="$OZ/runtime/jdk8fx/bin:$PATH" ant -q -f build-ant.xml distribution ) \
    >"$LOG/grassmarlin.log" 2>&1 && ok grassmarlin || bad grassmarlin
else
  echo "a library download failed after every mirror; check the connection and rerun ./install.sh" >"$LOG/grassmarlin.log"; bad grassmarlin
fi
# Ghidra: official NSA release from GitHub (Mac and Linux), plus the exact Java version that release asks for,
# kept inside Oz (runtime/jdk-ghidra) — no admin password, no system Java needed.
if [ ! -x "$V/ghidra/ghidraRun" ]; then
  Z=$(curl -s https://api.github.com/repos/NationalSecurityAgency/ghidra/releases/latest | grep -oE 'https://[^"]+_PUBLIC_[0-9]+\.zip' | head -1)
  { echo "release: ${Z:-none found}"; [ -n "$Z" ] && curl -sfL --retry 4 "$Z" -o /tmp/oz_ghidra.zip && unzip -q -o /tmp/oz_ghidra.zip -d "$OZ/runtime" && rm -f /tmp/oz_ghidra.zip; } >"$LOG/ghidra.log" 2>&1
  G=$(ls -d "$OZ"/runtime/ghidra_*_PUBLIC 2>/dev/null | tail -1)
  [ -n "${G:-}" ] && ln -sfn "$G" "$V/ghidra"
fi
JMIN=$(grep -E '^application.java.min=' "$V/ghidra/Ghidra/application.properties" 2>/dev/null | cut -d= -f2); JMIN=${JMIN:-21}
JHAVE=$("$OZ/runtime/jdk-ghidra/bin/java" -version 2>&1 | head -1 | grep -oE '"[0-9]+' | tr -d '"')
if [ "${JHAVE:-0}" -lt "$JMIN" ] 2>/dev/null; then
  U=$(curl -s "https://api.azul.com/metadata/v1/zulu/packages/?java_version=$JMIN&os=$AZOS&arch=$AZ&java_package_type=jdk&javafx_bundled=false&archive_type=tar.gz&latest=true&release_status=ga" | python3 -c "import json,sys;print(json.load(sys.stdin)[0]['download_url'])" 2>/dev/null)
  if [ -n "$U" ]; then
    rm -rf "$OZ/runtime/jdk-ghidra-dl"; mkdir -p "$OZ/runtime/jdk-ghidra-dl"
    curl -sfL --retry 4 "$U" -o /tmp/oz_jdkg.tgz && tar xzf /tmp/oz_jdkg.tgz -C "$OZ/runtime/jdk-ghidra-dl" && rm -f /tmp/oz_jdkg.tgz
    J=$(find "$OZ/runtime/jdk-ghidra-dl" -name java -path "*/bin/*" -type f | head -1)
    [ -n "$J" ] && ln -sfn "$(dirname "$(dirname "$J")")" "$OZ/runtime/jdk-ghidra"
  fi
  echo "java for ghidra: wants $JMIN, got $("$OZ/runtime/jdk-ghidra/bin/java" -version 2>&1 | head -1)" >>"$LOG/ghidra.log"
fi
rm -rf "$OZ/runtime/jdk21" "$OZ/runtime/jdk21-dl"   # earlier v1.2.2 layout
# The public Ghidra release ships its decompiler only for Intel Linux/Windows/Mac. On Apple Silicon or ARM Linux,
# compile it here (NSA's own Gradle task; needs the Xcode command line tools or a C++ compiler).
case "$OS-$AZ" in Darwin-aarch64) GP=mac_arm_64;; Darwin-x64) GP=mac_x86_64;; *-aarch64) GP=linux_arm_64;; *) GP=linux_x86_64;; esac
if [ -x "$V/ghidra/ghidraRun" ] && [ ! -x "$V/ghidra/Ghidra/Features/Decompiler/os/$GP/decompile" ] && [ ! -x "$V/ghidra/Ghidra/Features/Decompiler/build/os/$GP/decompile" ]; then
  ( cd "$V/ghidra/support/gradle" && JAVA_HOME="$OZ/runtime/jdk-ghidra" PATH="$OZ/runtime/jdk-ghidra/bin:$PATH" ./gradlew -q buildNatives ) >"$LOG/ghidra-natives.log" 2>&1
fi
[ -x "$V/ghidra/ghidraRun" ] && [ -x "$OZ/runtime/jdk-ghidra/bin/java" ] && { [ -x "$V/ghidra/Ghidra/Features/Decompiler/os/$GP/decompile" ] || [ -x "$V/ghidra/Ghidra/Features/Decompiler/build/os/$GP/decompile" ]; } && ok ghidra || bad ghidra
command -v tor >/dev/null && ok tor || bad tor

echo "== Oz: Rust app (oz, oz-desk) and Craft launcher"
# Use a Rust toolchain that actually runs (a broken Homebrew cargo is skipped); install rustup if none works.
CARGO=""
for c in "$HOME/.cargo/bin/cargo" "$(command -v cargo 2>/dev/null)"; do
  [ -n "$c" ] && [ -x "$c" ] && "$c" --version >/dev/null 2>&1 && { CARGO="$c"; break; }
done
if [ -z "$CARGO" ]; then
  curl -sSf https://sh.rustup.rs | sh -s -- -y -q --no-modify-path >"$LOG/rustup.log" 2>&1
  "$HOME/.cargo/bin/cargo" --version >/dev/null 2>&1 && CARGO="$HOME/.cargo/bin/cargo"
fi
case "$CARGO" in "$HOME/.cargo/bin/"*) export PATH="$HOME/.cargo/bin:$PATH"; "$HOME/.cargo/bin/rustup" default stable >/dev/null 2>&1 || true;; esac
if [ -n "$CARGO" ]; then
  "$CARGO" build --release --manifest-path "$OZ/app/Cargo.toml" >"$LOG/app.log" 2>&1 && ok app || bad app
  "$CARGO" build --release --manifest-path "$OZ/vendor/craft-launcher/Cargo.toml" -p artcraft-launcher >"$LOG/craft.log" 2>&1 && ok craft || bad craft
else
  echo "no working Rust toolchain; see logs/rustup.log" >"$LOG/app.log"; bad app; bad craft
fi

[ -f "$OZ/oz.keys" ] || cp "$OZ/oz.keys.example" "$OZ/oz.keys"
ln -sf "$OZ/app/target/release/oz" "$B/oz"
ln -sf "$OZ/app/target/release/oz-desk" "$B/oz-desk"
chmod +x "$OZ/oz.sh"
if [ "$OS" = "Darwin" ]; then   # double-clickable Oz.app in the Oz folder
  # The app's main program is the real Oz desktop binary (macOS refuses unsigned script launchers),
  # it gets its folder through LSEnvironment, and it is signed locally (ad hoc) so Gatekeeper opens it.
  A="$OZ/Oz.app/Contents"; rm -rf "$OZ/Oz.app"; mkdir -p "$A/MacOS"
  cp "$OZ/app/target/release/oz-desk" "$A/MacOS/Oz"
  cat >"$A/Info.plist" <<PLIST
<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0"><dict>
<key>CFBundleName</key><string>Oz</string><key>CFBundleDisplayName</key><string>Oz</string>
<key>CFBundleExecutable</key><string>Oz</string><key>CFBundleIdentifier</key><string>com.billysorrells.oz</string>
<key>CFBundlePackageType</key><string>APPL</string><key>CFBundleInfoDictionaryVersion</key><string>6.0</string>
<key>CFBundleShortVersionString</key><string>1.2</string><key>CFBundleVersion</key><string>1.2.4</string>
<key>LSMinimumSystemVersion</key><string>11.0</string><key>NSHighResolutionCapable</key><true/>
<key>LSEnvironment</key><dict><key>OZ_HOME</key><string>$OZ</string></dict>
</dict></plist>
PLIST
  codesign --force --deep -s - "$OZ/Oz.app" >/dev/null 2>&1 || true
  /System/Library/Frameworks/CoreServices.framework/Frameworks/LaunchServices.framework/Support/lsregister -f "$OZ/Oz.app" >/dev/null 2>&1 || true
  echo "  • Oz.app is ready in your Oz folder — drag it to Applications or the Dock"
fi
echo
echo "Oz installed. Add to PATH:  export PATH=\"$B:\$PATH\""
echo "Then:  oz  (terminal app)  ·  oz-desk  (desktop app)  ·  oz <component> ARGS  (one command)"
