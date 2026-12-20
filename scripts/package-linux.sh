#!/bin/sh
# Build and independently verify Linux deb/AppImage packages and updater metadata.
# Use --verify-only to re-verify existing packages without rebuilding.
set -eu

verify_only=0
output="target/linux"
while [ "$#" -gt 0 ]; do
	case "$1" in
		--verify-only) verify_only=1; shift ;;
		--package-dir)
			[ "$#" -ge 2 ] || { echo "--package-dir needs a path" >&2; exit 2; }
			output=$2
			shift 2
			;;
		*) echo "unexpected argument: $1" >&2; exit 2 ;;
	esac
done

if [ "$(uname -s)" != "Linux" ]; then
	echo "Linux package tools are required" >&2
	exit 1
fi
for tool in dpkg-deb dpkg ar sha256sum node cargo; do
	command -v "$tool" >/dev/null 2>&1 || { echo "missing tool: $tool" >&2; exit 1; }
done

root=$(CDPATH= cd -- "$(dirname -- "$0")/.." && pwd)
cd "$root"

version=$(node -e 'process.stdout.write(JSON.parse(require("fs").readFileSync("package.json","utf8")).version)')
machine=$(uname -m)
case "$machine" in
	x86_64|amd64) arch=amd64; platform=linux-x86_64 ;;
	aarch64|arm64) arch=arm64; platform=linux-aarch64 ;;
	*) echo "unsupported Linux architecture: $machine" >&2; exit 1 ;;
esac

target_dir=$(node -e 'const {execFileSync}=require("child_process"); const m=JSON.parse(execFileSync("cargo",["metadata","--locked","--no-deps","--format-version","1","--manifest-path","src-tauri/Cargo.toml"],{encoding:"utf8"})); process.stdout.write(m.target_directory)')
bundle_dir="$target_dir/release/bundle"
deb_name="DevEnvLite_${version}_${arch}.deb"
appimage_name="DevEnvLite_${version}_${arch}.AppImage"
updater_name="updater.json"

if [ "$verify_only" -eq 0 ]; then
	if [ -z "${TAURI_SIGNING_PRIVATE_KEY:-}" ]; then
		echo "TAURI_SIGNING_PRIVATE_KEY is required to create updater artifacts" >&2
		exit 1
	fi
	rm -rf "$output"
	APPIMAGE_EXTRACT_AND_RUN=1 pnpm exec tauri build --ci --bundles deb,appimage
fi

mkdir -p "$output"

deb_src=$(find "$bundle_dir/deb" -maxdepth 1 -type f -name '*.deb' 2>/dev/null | head -n 1 || true)
appimage_src=$(find "$bundle_dir/appimage" -maxdepth 1 -type f -name '*.AppImage' 2>/dev/null | head -n 1 || true)
appimage_sig_src=$(find "$bundle_dir/appimage" -maxdepth 1 -type f -name '*.sig' 2>/dev/null | head -n 1 || true)

if [ "$verify_only" -eq 0 ]; then
	[ -n "$deb_src" ] && [ -f "$deb_src" ] || { echo "missing built deb under $bundle_dir/deb" >&2; exit 1; }
	[ -n "$appimage_src" ] && [ -f "$appimage_src" ] || { echo "missing built AppImage under $bundle_dir/appimage" >&2; exit 1; }
	[ -n "$appimage_sig_src" ] && [ -f "$appimage_sig_src" ] || { echo "missing AppImage updater signature" >&2; exit 1; }
	cp "$deb_src" "$output/$deb_name"
	cp "$appimage_src" "$output/$appimage_name"
	cp "$appimage_sig_src" "$output/$appimage_name.sig"
fi

for file in "$output/$deb_name" "$output/$appimage_name" "$output/$appimage_name.sig"; do
	[ -f "$file" ] || { echo "missing package file: $file" >&2; exit 1; }
done

# Verify updater signature is non-empty.
signature=$(tr -d '[:space:]' < "$output/$appimage_name.sig")
[ "${#signature}" -ge 20 ] || { echo "empty AppImage updater signature" >&2; exit 1; }

# Verify deb metadata and payload.
expected_package=$(node -e 'const conf=JSON.parse(require("fs").readFileSync("src-tauri/tauri.conf.json","utf8")); process.stdout.write(conf.productName.replace(/([a-z0-9])([A-Z])/g,"$1-$2").toLowerCase())')
control=$(dpkg-deb -f "$output/$deb_name" Package Version Architecture Depends)
echo "$control" | grep -qx "Package: $expected_package" || { echo "unexpected deb package name (expected $expected_package): $control" >&2; exit 1; }
echo "$control" | grep -qx "Version: $version" || { echo "incorrect deb version" >&2; exit 1; }
echo "$control" | grep -qx "Architecture: $arch" || { echo "incorrect deb architecture" >&2; exit 1; }
for dep in libwebkit2gtk-4.1-0 libgtk-3-0 libayatana-appindicator3-1 librsvg2-2; do
	echo "$control" | grep -q "$dep" || { echo "missing deb dependency: $dep" >&2; exit 1; }
done
members=$(ar t "$output/$deb_name")
echo "$members" | grep -qx 'debian-binary' || { echo "missing debian-binary" >&2; exit 1; }
echo "$members" | grep -q '^control\.tar' || { echo "missing control archive" >&2; exit 1; }
echo "$members" | grep -q '^data\.tar' || { echo "missing data archive" >&2; exit 1; }
echo "$members" | grep -q '_gpg' && { echo "unexpected signature member in unsigned deb" >&2; exit 1; }

stage=$(mktemp -d)
trap 'rm -rf "$stage"' EXIT
dpkg-deb -x "$output/$deb_name" "$stage"
bin_count=$(find "$stage/usr/bin" -maxdepth 1 -type f -perm -u+x 2>/dev/null | wc -l)
[ "$bin_count" -ge 1 ] || { echo "missing deb executable payload" >&2; exit 1; }
find "$stage/usr/share/applications" -maxdepth 1 -type f -name '*.desktop' | grep -q . || { echo "missing deb desktop entry" >&2; exit 1; }

# Verify AppImage is executable and has the AppImage type-2 magic bytes.
[ -x "$output/$appimage_name" ] || { echo "AppImage is not executable" >&2; exit 1; }
magic=$(dd if="$output/$appimage_name" bs=1 skip=8 count=3 2>/dev/null | od -An -tx1 | tr -d ' \n')
[ "$magic" = "414902" ] || { echo "invalid AppImage magic: $magic" >&2; exit 1; }

# Verify or write SHA-256 digests for main assets.
for asset in "$deb_name" "$appimage_name"; do
	file="$output/$asset"
	digest="$file.sha256"
	actual=$(sha256sum "$file" | cut -d' ' -f1)
	if [ "$verify_only" -eq 1 ]; then
		[ -f "$digest" ] || { echo "missing checksum: $digest" >&2; exit 1; }
		expected=$(tr -d '[:space:]' < "$digest")
		[ "$actual" = "$expected" ] || { echo "SHA256 mismatch for $asset" >&2; exit 1; }
	else
		printf '%s\n' "$actual" > "$digest"
	fi
done

# Write or verify the updater manifest fragment.
if [ "$verify_only" -eq 0 ]; then
	VERSION="$version" PLATFORM="$platform" ASSET="$appimage_name" SIG_FILE="$output/$appimage_name.sig" OUT="$output/$updater_name" node -e '
const fs = require("node:fs");
const tag = `v${process.env.VERSION}`;
const asset = process.env.ASSET;
const url = `https://github.com/ddki/devEnvLite/releases/download/${tag}/${asset}`;
const signature = fs.readFileSync(process.env.SIG_FILE, "utf8").trim();
fs.writeFileSync(process.env.OUT, JSON.stringify({ [process.env.PLATFORM]: { signature, url } }, null, 2) + "\n");
'
else
	[ -f "$output/$updater_name" ] || { echo "missing updater manifest fragment" >&2; exit 1; }
	VERSION="$version" PLATFORM="$platform" node -e '
const fs = require("node:fs");
const data = JSON.parse(fs.readFileSync(process.argv[1], "utf8"));
const entry = data[process.env.PLATFORM];
if (!entry || !entry.signature || !entry.url) throw new Error("incomplete updater fragment");
if (!entry.url.startsWith(`https://github.com/ddki/devEnvLite/releases/download/v${process.env.VERSION}/`)) throw new Error("unexpected updater url");
if (entry.signature.length < 20) throw new Error("empty updater signature");
' "$output/$updater_name"
fi

echo "Linux $version ($arch) packages verified:"
echo "  $output/$deb_name"
echo "  $output/$appimage_name"
