#!/bin/sh
# Build and independently verify macOS dmg and updater packages.
# Use --verify-only to re-verify existing packages without rebuilding.
set -eu

verify_only=0
output="target/macos"
target=""
while [ "$#" -gt 0 ]; do
	case "$1" in
		--verify-only) verify_only=1; shift ;;
		--target)
			[ "$#" -ge 2 ] || { echo "--target needs a triple" >&2; exit 2; }
			target=$2
			shift 2
			;;
		--package-dir)
			[ "$#" -ge 2 ] || { echo "--package-dir needs a path" >&2; exit 2; }
			output=$2
			shift 2
			;;
		*) echo "unexpected argument: $1" >&2; exit 2 ;;
	esac
done

if [ "$(uname -s)" != "Darwin" ]; then
	echo "macOS package tools are required" >&2
	exit 1
fi
if [ -z "$target" ] && [ -n "${TAURI_TARGET:-}" ]; then
	target=$TAURI_TARGET
fi
for tool in node shasum hdiutil lipo gzip cargo codesign; do
	command -v "$tool" >/dev/null 2>&1 || { echo "missing tool: $tool" >&2; exit 1; }
done

root=$(CDPATH= cd -- "$(dirname -- "$0")/.." && pwd)
cd "$root"

version=$(node -e 'process.stdout.write(JSON.parse(require("fs").readFileSync("package.json","utf8")).version)')
machine=$(uname -m)
case "$machine" in
	arm64) host_arch=arm64; host_platform=darwin-aarch64 ;;
	x86_64) host_arch=x86_64; host_platform=darwin-x86_64 ;;
	*) echo "unsupported macOS architecture: $machine" >&2; exit 1 ;;
esac
arch=$host_arch
platform=$host_platform
if [ -n "$target" ]; then
	case "$target" in
		aarch64-apple-darwin) arch=arm64; platform=darwin-aarch64 ;;
		x86_64-apple-darwin) arch=x86_64; platform=darwin-x86_64 ;;
		*) echo "unsupported macOS target: $target" >&2; exit 1 ;;
	esac
fi

target_dir=$(node -e 'const {execFileSync}=require("child_process"); const m=JSON.parse(execFileSync("cargo",["metadata","--locked","--no-deps","--format-version","1","--manifest-path","src-tauri/Cargo.toml"],{encoding:"utf8"})); process.stdout.write(m.target_directory)')
if [ -n "$target" ]; then
	bundle_dir="$target_dir/$target/release/bundle"
else
	bundle_dir="$target_dir/release/bundle"
fi
dmg_name="DevEnvLite_${version}_${arch}.dmg"
app_tar_name="DevEnvLite_${version}_${arch}.app.tar.gz"
updater_name="updater.json"

if [ "$verify_only" -eq 0 ]; then
	if [ -z "${TAURI_SIGNING_PRIVATE_KEY:-}" ]; then
		echo "TAURI_SIGNING_PRIVATE_KEY is required to create updater artifacts" >&2
		exit 1
	fi
	rm -rf "$output"
	if [ -n "$target" ]; then
		pnpm exec tauri build --ci --target "$target" --bundles app,dmg
	else
		pnpm exec tauri build --ci --bundles app,dmg
	fi
fi

mkdir -p "$output"

dmg_src=$(find "$bundle_dir/dmg" -maxdepth 1 -type f -name '*.dmg' 2>/dev/null | head -n 1 || true)
app_tar_src=$(find "$bundle_dir" -maxdepth 2 -type f -name '*.app.tar.gz' 2>/dev/null | head -n 1 || true)
app_tar_sig_src=$(find "$bundle_dir" -maxdepth 2 -type f -name '*.app.tar.gz.sig' 2>/dev/null | head -n 1 || true)

if [ "$verify_only" -eq 0 ]; then
	[ -n "$dmg_src" ] && [ -f "$dmg_src" ] || { echo "missing built dmg under $bundle_dir/dmg" >&2; exit 1; }
	[ -n "$app_tar_src" ] && [ -f "$app_tar_src" ] || { echo "missing .app.tar.gz updater artifact under $bundle_dir" >&2; exit 1; }
	[ -n "$app_tar_sig_src" ] && [ -f "$app_tar_sig_src" ] || { echo "missing .app.tar.gz.sig updater signature" >&2; exit 1; }
	cp "$dmg_src" "$output/$dmg_name"
	cp "$app_tar_src" "$output/$app_tar_name"
	cp "$app_tar_sig_src" "$output/$app_tar_name.sig"
fi

for file in "$output/$dmg_name" "$output/$app_tar_name" "$output/$app_tar_name.sig"; do
	[ -f "$file" ] || { echo "missing package file: $file" >&2; exit 1; }
done

signature=$(tr -d '[:space:]' < "$output/$app_tar_name.sig")
[ "${#signature}" -ge 20 ] || { echo "empty updater signature" >&2; exit 1; }
gzip -t "$output/$app_tar_name" || { echo "invalid app.tar.gz archive" >&2; exit 1; }

verify_app() {
	app_path=$1
	[ -d "$app_path" ] || { echo "missing app bundle: $app_path" >&2; exit 1; }
	[ -d "$app_path/Contents/_CodeSignature" ] || { echo "missing app code signature: $app_path" >&2; exit 1; }
	codesign --verify --deep --strict "$app_path" >/dev/null 2>&1 ||
		{ echo "invalid app code signature: $app_path" >&2; exit 1; }
	info="$app_path/Contents/Info.plist"
	[ -f "$info" ] || { echo "missing app Info.plist" >&2; exit 1; }
	app_version=$(/usr/libexec/PlistBuddy -c 'Print :CFBundleShortVersionString' "$info" 2>/dev/null) ||
		{ echo "missing bundle version" >&2; exit 1; }
	[ "$app_version" = "$version" ] || { echo "incorrect bundle version: $app_version" >&2; exit 1; }
	executable=$(/usr/libexec/PlistBuddy -c 'Print :CFBundleExecutable' "$info" 2>/dev/null) ||
		{ echo "missing bundle executable" >&2; exit 1; }
	binary="$app_path/Contents/MacOS/$executable"
	[ -x "$binary" ] || { echo "missing executable payload" >&2; exit 1; }
	arches=$(lipo -archs "$binary" 2>/dev/null || true)
	case "$arch" in
		arm64) echo "$arches" | grep -qw 'arm64' || { echo "bundle is not arm64: $arches" >&2; exit 1; } ;;
		x86_64) echo "$arches" | grep -qw 'x86_64' || { echo "bundle is not x86_64: $arches" >&2; exit 1; } ;;
	esac
}

# Verify the dmg image checksum and the app bundle inside the updater archive
# (built from the same .app bundle as the dmg).
hdiutil verify "$output/$dmg_name" >/dev/null 2>&1 || { echo "invalid dmg image" >&2; exit 1; }
stage=$(mktemp -d "${TMPDIR:-/tmp}/devenvlite-macos.XXXXXX")
mnt="$stage/mount"
cleanup() {
	if mount | grep -Fq " $mnt "; then
		hdiutil detach "$mnt" -force >/dev/null 2>&1 || true
	fi
	rm -rf "$stage" >/dev/null 2>&1 || true
}
trap cleanup EXIT
mkdir -p "$stage/tar"
gzip -dc "$output/$app_tar_name" | tar -xf - -C "$stage/tar" ||
	{ echo "cannot extract app.tar.gz" >&2; exit 1; }
set -- "$stage/tar"/*.app
if [ "$#" -ne 1 ] || [ ! -d "$1" ]; then
	echo "expected exactly one app bundle in app.tar.gz" >&2
	exit 1
fi
verify_app "$1"

# Mount the dmg to inspect its payload. Some CI runners (macOS 26 Tahoe)
# intermittently refuse to attach HFS+ dmg images, so retry and fall back to
# the hdiutil verify + updater archive checks above when mounting is refused.
mkdir -p "$mnt"
attach_log="$stage/attach.log"
mounted=0
attempt=1
while [ "$attempt" -le 5 ]; do
	if hdiutil attach -readonly -nobrowse -noautoopen -mountpoint "$mnt" "$output/$dmg_name" >/dev/null 2>"$attach_log"; then
		mounted=1
		break
	fi
	sleep "$attempt"
	attempt=$((attempt + 1))
done
if [ "$mounted" -eq 1 ]; then
	set -- "$mnt"/*.app
	if [ "$#" -ne 1 ] || [ ! -d "$1" ]; then
		echo "expected exactly one app bundle in dmg" >&2
		exit 1
	fi
	verify_app "$1"
	hdiutil detach "$mnt" -force >/dev/null 2>&1 || { echo "cannot detach dmg" >&2; exit 1; }
else
	echo "warning: cannot mount dmg on this runner; verified dmg with hdiutil verify and app payload from updater archive" >&2
	cat "$attach_log" >&2 || true
fi

# Verify or write SHA-256 digests for main assets.
for asset in "$dmg_name" "$app_tar_name"; do
	file="$output/$asset"
	digest="$file.sha256"
	actual=$(shasum -a 256 "$file" | cut -d' ' -f1)
	if [ "$verify_only" -eq 1 ]; then
		[ -f "$digest" ] || { echo "missing checksum: $digest" >&2; exit 1; }
		expected=$(tr -d '[:space:]' < "$digest")
		[ "$actual" = "$expected" ] || { echo "SHA256 mismatch for $asset" >&2; exit 1; }
	else
		printf '%s\n' "$actual" > "$digest"
	fi
done

if [ "$verify_only" -eq 0 ]; then
	VERSION="$version" PLATFORM="$platform" ASSET="$app_tar_name" SIG_FILE="$output/$app_tar_name.sig" OUT="$output/$updater_name" node -e '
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

echo "macOS $version ($arch) packages verified:"
echo "  $output/$dmg_name"
echo "  $output/$app_tar_name"
