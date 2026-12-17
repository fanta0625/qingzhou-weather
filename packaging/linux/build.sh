#!/bin/sh
# Build from the repository on Linux. The staging area must preserve Unix modes.
set -eu
cd "$(dirname "$0")/../.."
root=$PWD
assets="$root/packaging/linux"
out="$root/dist/linux"
version=${QINGZHOU_VERSION:-$(awk -F'"' '/^version = / { print $2; exit }' Cargo.toml)}
arch=${1:-$(dpkg --print-architecture)}
test "$(uname -s)" = Linux
dpkg --validate-version "$version"
export QINGZHOU_VERSION="$version" LC_ALL=C
mkdir -p "$out"
case "$arch" in
    amd64) machine="Advanced Micro Devices X86-64" ;;
    i386) machine="Intel 80386" ;;
    loong64) machine="LoongArch" ;;
    *) echo "Unsupported architecture: $arch" >&2; exit 1 ;;
esac
if [ "$arch" = "$(dpkg --print-architecture)" ]; then
    cargo build --release --locked
    binary="${CARGO_TARGET_DIR:-target}/release/qingzhou"
    actual=$("$binary" --version)
else
    case "$arch" in
        i386)
            triple=i686-linux-gnu
            emulator=qemu-i386
            export CARGO_TARGET_I686_UNKNOWN_LINUX_GNU_LINKER="$triple-gcc" ;;
        loong64)
            triple=loongarch64-linux-gnu
            emulator=qemu-loongarch64
            export CARGO_TARGET_LOONGARCH64_UNKNOWN_LINUX_GNU_LINKER="$triple-gcc" ;;
        *) echo "Cross build not supported: $arch" >&2; exit 1 ;;
    esac
    target="${triple%%-*}-unknown-linux-gnu"
    cargo build --release --locked --target "$target" --features vendored-tls
    binary="${CARGO_TARGET_DIR:-target}/$target/release/qingzhou"
    sysroot=${CROSS_SYSROOT:-/usr/$triple}
    actual=$("$emulator" -L "$sysroot" "$binary" --version)
    if [ "${GITHUB_ACTIONS:-}" = true ]; then
        cargo test --release --locked --target "$target" --features vendored-tls --bin qingzhou \
            --config "target.$target.runner=['$emulator', '-L', '$sysroot']" -- --test-threads=2
    fi
fi
test "$actual" = "qingzhou $version"
readelf -h "$binary" | grep -F 'Machine:' | grep -F "$machine"
stage=$(mktemp -d)
trap 'rm -rf -- "$stage"' EXIT
deb="$stage/package"
doc="$deb/usr/share/doc/qingzhou"
portable="qingzhou-$version-linux-$arch"
install -Dm755 "$binary" "$deb/usr/bin/qingzhou"
install -Dm644 "$assets/qingzhou.desktop" "$deb/usr/share/applications/qingzhou.desktop"
install -Dm644 "$assets/qingzhou.svg" "$deb/usr/share/icons/hicolor/scalable/apps/qingzhou.svg"
install -Dm644 LICENSE "$doc/LICENSE"
install -Dm644 vendor/iced_wgpu/LICENSE "$doc/iced_wgpu-LICENSE.txt"
install -Dm644 docs/guide.md "$doc/README.md"
install -Dm644 "$assets/tyme4rs-LICENSE.txt" "$doc/tyme4rs-LICENSE.txt"
mkdir -p "$stage/$portable" "$deb/DEBIAN" "$stage/debian"
cp "$deb/usr/bin/qingzhou" "$doc/"* "$deb/usr/share/icons/hicolor/scalable/apps/qingzhou.svg" "$stage/$portable/"
tar -czf "$out/$portable.tar.gz" --owner=0 --group=0 -C "$stage" "$portable"
cd "$stage"
touch debian/control
if [ "$arch" = "$(dpkg --print-architecture)" ]; then
    libs=$(dpkg-shlibdeps -O package/usr/bin/qingzhou | sed -n 's/^shlibs:Depends=//p')
else
    # Cross-built executables link OpenSSL statically. Do not infer dependencies
    # from the host's shared objects. Fail if the allowed runtime set changes.
    elf=package/usr/bin/qingzhou
    for lib in $(readelf -d "$elf" | sed -n 's/.*(NEEDED).*\[\(.*\)\]/\1/p'); do
        case "$lib" in
            libc.so.6|libm.so.6|libdl.so.2|libpthread.so.0|librt.so.1|libgcc_s.so.1) ;;
            ld-linux.so.2) test "$arch" = i386 ;;
            ld-linux-loongarch-lp64d.so.1) test "$arch" = loong64 ;;
            *) echo "Unmapped shared library: $lib" >&2; exit 1 ;;
        esac
    done
    glibc=$(readelf -V "$elf" | grep -oE 'GLIBC_[0-9.]+' | cut -d_ -f2 | sort -V | tail -1)
    test -n "$glibc"
    libs="libc6 (>= $glibc), libgcc-s1"
fi
test -n "$libs"
cat > "$deb/DEBIAN/control" <<EOF
Package: qingzhou
Version: $version
Architecture: $arch
Section: utils
Priority: optional
Maintainer: Qingzhou <qingzhou@localhost>
Installed-Size: $(du -sk "$deb/usr" | cut -f1)
Depends: $libs, ca-certificates, libxkbcommon0, libxkbcommon-x11-0, libx11-6, libx11-xcb1, libxcursor1, libxi6, libxrandr2, libwayland-client0, libwayland-cursor0, libwayland-egl1, libegl1, libvulkan1, fonts-arphic-ukai, fonts-noto-cjk, fonts-liberation
Recommends: mesa-vulkan-drivers | vulkan-icd
Description: Qingzhou desktop weather forecast
 Animated ink landscapes, local weather and seven-day forecasts for X11 and Wayland.
EOF
file="qingzhou_${version}_$arch.deb"
dpkg-deb --build --root-owner-group "$deb" "$out/$file"
test "$(dpkg-deb -f "$out/$file" Architecture)" = "$arch"
test "$(dpkg-deb -f "$out/$file" Version)" = "$version"
cd "$out"
sha256sum "$file" "$portable.tar.gz" > SHA256SUMS
