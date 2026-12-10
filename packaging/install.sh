#!/bin/sh
set -eu
cd "$(dirname "$0")/.."

BIN_DIR="${BIN_DIR:-$HOME/.local/bin}"
APP_DIR="${APP_DIR:-$HOME/.local/share/applications}"
ICON_DIR="${ICON_DIR:-$HOME/.local/share/icons/hicolor/256x256/apps}"

cargo build --release --locked

install -d "$BIN_DIR" "$APP_DIR" "$ICON_DIR"
install -m 755 target/release/red-dwarf-daleks "$BIN_DIR/red-dwarf-daleks"
install -m 644 packaging/red-dwarf-daleks.desktop "$APP_DIR/red-dwarf-daleks.desktop"
install -m 644 packaging/red-dwarf-daleks.png "$ICON_DIR/red-dwarf-daleks.png"

printf 'Installed Red Dwarf: Dalek Incursion\n'
printf '  binary:  %s\n' "$BIN_DIR/red-dwarf-daleks"
printf '  desktop: %s\n' "$APP_DIR/red-dwarf-daleks.desktop"
printf '  icon:    %s\n' "$ICON_DIR/red-dwarf-daleks.png"
printf 'If %s is not on your PATH, edit the desktop file or add it.\n' "$BIN_DIR"
