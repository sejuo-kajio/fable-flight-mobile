#!/usr/bin/env bash
# Les assets binaires (78 Mo : modeles, audio, polices, icone) ne sont pas
# committes dans ce repo. Ils sont recuperes depuis les sources publiques
# v1.0.14 du fork amont, epinglees par sha256, puis extraits tels quels.
# Aucun asset n'est modifie par ce build : seuls le code et le packaging
# portent les correctifs Mali (voir README).
set -euo pipefail
URL="https://github.com/maxi000q/fable-flight-mobile/archive/refs/tags/v1.0.14.tar.gz"
SHA256="94a176cd37ef43a66c6cc2b13a5dda28fd01eabd616fdbb9a2e60af6884f238f"
TMP="$(mktemp -d)"
trap 'rm -rf "$TMP"' EXIT
curl -fsSL "$URL" -o "$TMP/v1014.tar.gz"
echo "$SHA256  $TMP/v1014.tar.gz" | sha256sum -c -
tar -xzf "$TMP/v1014.tar.gz" -C "$TMP"
SRC="$(find "$TMP" -maxdepth 1 -type d -name 'fable-flight-mobile-*' | head -1)"
test -n "$SRC"
rm -rf assets android-apk/res
cp -a "$SRC/assets" assets
mkdir -p android-apk
cp -a "$SRC/android-apk/res" android-apk/res
echo "Assets v1.0.14 recuperes et verifies (sha256 OK) :"
du -sh assets android-apk/res
