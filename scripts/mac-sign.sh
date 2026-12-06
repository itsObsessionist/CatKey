#!/bin/bash
# Signs the Mac app with Cat Key's own certificate, the same one every time.
#
# Why: macOS remembers an app's permissions (Accessibility, Screen Recording...) by how it is
# signed. Signed "ad hoc" (no certificate), every build looks like a new app to it, so the
# permissions had to be given again after each update. Signed with one certificate, every
# update is the same Cat Key to macOS and the permissions stay.
#
# The certificate is a GitHub secret: MAC_CERT_P12 (the .p12 file, base64) and
# MAC_CERT_PASSWORD. Without them (a fork, a pull request), it signs ad hoc as before.
#
#   scripts/mac-sign.sh "path/to/Cat Key.app"
set -u
APP="$1"

adhoc() {
  echo "::warning title=Mac signing::$1 Signed ad hoc: macOS will ask for Cat Key's permissions again after this update."
  codesign --force --deep --sign - "$APP"
  exit 0
}

[ -n "${MAC_CERT_P12:-}" ] || adhoc "No MAC_CERT_P12 secret."

KC="$RUNNER_TEMP/catkey-sign.keychain-db"
KP="$(uuidgen)"
P12="$RUNNER_TEMP/catkey-sign.p12"
trap 'rm -f "$P12"' EXIT

security create-keychain -p "$KP" "$KC" || adhoc "Couldn't make a keychain."
security set-keychain-settings -lut 3600 "$KC"
security unlock-keychain -p "$KP" "$KC"
printf '%s' "$MAC_CERT_P12" | base64 --decode > "$P12" || adhoc "The MAC_CERT_P12 secret isn't base64."
security import "$P12" -k "$KC" -P "${MAC_CERT_PASSWORD:-}" -T /usr/bin/codesign >/dev/null || adhoc "The certificate didn't import (wrong MAC_CERT_PASSWORD?)."
security set-key-partition-list -S apple-tool:,apple:,codesign: -s -k "$KP" "$KC" >/dev/null
# This keychain first, then the ones that were there.
security list-keychains -d user -s "$KC" $(security list-keychains -d user | tr -d '"')

# The certificate by its fingerprint (a self-made one isn't "trusted", and doesn't need to be).
HASH="$(security find-certificate -a -Z "$KC" | awk '/SHA-1 hash:/ { print $3; exit }')"
[ -n "$HASH" ] || adhoc "No certificate in the secret."

codesign --force --deep --sign "$HASH" --keychain "$KC" "$APP" || adhoc "codesign didn't take the certificate."
codesign --verify --deep "$APP" 2>&1 | tail -2
REQ="$(codesign -d -r- "$APP" 2>&1 | grep designated || true)"
echo "::notice title=Mac signing::Signed with Cat Key's certificate. macOS knows it as: ${REQ#*=> }"
