#!/bin/sh
set -eu

if [ "$(uname -s)" != Darwin ] || [ "$#" -ne 2 ]; then
    echo "Usage on macOS: sh apps/venus-run/install.sh CHECKOUT DESTINATION" >&2
    exit 2
fi

checkout=$(cd "$1" && pwd)
mkdir -p "$2"
destination=$(cd "$2" && pwd)
root=$(CDPATH= cd -- "$(dirname -- "$0")/../.." && pwd)
flasher="$checkout/.espup/bin/espflash"
if [ "$("$flasher" --version)" != "espflash 4.6.0" ]; then
    echo "Install the pinned espflash in CHECKOUT/.espup/bin first." >&2
    exit 1
fi

cd "$root"
cargo build --locked --release -p venus-run -p tama-sim --bin venus-run --bin tama-sim
stage=$(mktemp -d "$root/target/venus-run.XXXXXXXX")
trap 'rm -rf "$stage"' EXIT
app="$stage/Venus Run.app"
contents="$app/Contents"
mkdir -p "$contents/MacOS" "$contents/Resources"
cp apps/venus-run/Info.plist "$contents/Info.plist"
cp target/release/venus-run "$contents/MacOS/venus-run"
cp target/release/tama-sim "$flasher" "$contents/Resources/"
printf '%s\n' "$checkout" > "$contents/Resources/checkout.txt"

target/release/venus-run --make-icon "$contents/Resources/Venus.icns"
codesign --force --deep --sign - "$app"
ditto "$app" "$destination/Venus Run.app"
