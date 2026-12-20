#!/usr/bin/env bash
# Um perfil descartável e um barramento privado evitam efeitos na sessão real.
set -euo pipefail
cd "$(dirname "$0")/.."
desktop-file-validate packaging/linux/rustfiles.desktop
profile=$(mktemp -d)
trap 'rm -rf -- "$profile"' EXIT
export HOME="$profile" XDG_CONFIG_HOME="$profile/config" XDG_DATA_HOME="$profile/data" XDG_CURRENT_DESKTOP=generic
export XDG_RUNTIME_DIR="$profile/runtime"
mkdir -p "$XDG_CONFIG_HOME" "$XDG_DATA_HOME/applications" "$XDG_RUNTIME_DIR"
chmod 700 "$XDG_RUNTIME_DIR"
export PATH="$PWD/target/release:$PATH"
unset DE XDG_SESSION_DESKTOP DESKTOP_SESSION
cp packaging/linux/rustfiles.desktop "$XDG_DATA_HOME/applications/before.desktop"
printf '[Default Applications]\ninode/directory=before.desktop\n' >"$XDG_CONFIG_HOME/mimeapps.list"
export DBUS_SESSION_BUS_ADDRESS="unix:path=$profile/unused"
test "$(xdg-mime query default inode/directory)" = before.desktop
target/release/rustfiles --set-default
desktop-file-validate "$XDG_DATA_HOME/applications/rustfiles.desktop"
grep -qx "Icon=rustfiles" "$XDG_DATA_HOME/applications/rustfiles.desktop"
cmp packaging/linux/rustfiles.svg "$XDG_DATA_HOME/icons/hicolor/scalable/apps/rustfiles.svg"
test "$(xdg-mime query default inode/directory)" = rustfiles.desktop
target/release/rustfiles --restore-default
test "$(xdg-mime query default inode/directory)" = before.desktop
dbus-run-session -- /usr/bin/python3 -I tools/check_portal.py
