#!/bin/sh
# Builds the Linux release artifacts into dist/:
#   keyless_<version>_amd64.deb, Keyless-<version>-x86_64.AppImage, SHA256SUMS-linux.txt
# Used by the release workflow and for local testing. Needs dpkg-deb; the AppImage also
# needs appimagetool (set APPIMAGETOOL to its path) and is skipped without it.
# Build on the oldest distro you support: the binary needs that glibc or newer.
set -eu
root=$(cd "$(dirname "$0")/.." && pwd)
cd "$root"

version=$(cargo metadata --format-version 1 --no-deps |
    sed -n 's/.*"name":"keyless","version":"\([^"]*\)".*/\1/p')
[ -n "$version" ] || { echo "cannot read the version" >&2; exit 1; }
echo "Keyless $version"
# Pre-releases (0.2.0-rc.1) become 0.2.0~rc.1 in the package: apt sorts "~" before the
# final release, but would read "-rc.1" as a later revision of 0.2.0.
debversion=$(echo "$version" | sed 's/-/~/')
# Installing a pre-release subscribes to the testing channel, which gets every release.
case "$version" in *-*) suite=testing ;; *) suite=stable ;; esac

cargo build --release --locked -p keyless

stage=target/package-linux
dist=dist
rm -rf "$stage" && mkdir -p "$stage" "$dist"

# Files installed under /usr, shared by both packages. The binary lives in
# /usr/lib/keyless next to its license list (the About page opens it from there).
usr="$stage/usr"
install -Dm755 target/release/keyless "$usr/lib/keyless/keyless"
install -Dm644 LICENSE README.md packaging/licenses/* assets/fonts/OFL-*.txt -t "$usr/lib/keyless/"
if command -v cargo-about >/dev/null; then
    cargo about generate --fail packaging/about.hbs -o "$usr/lib/keyless/THIRD_PARTY_LICENSES.html"
else
    echo "warning: cargo-about not installed: skipping THIRD_PARTY_LICENSES.html" >&2
fi
mkdir -p "$usr/bin" && ln -s ../lib/keyless/keyless "$usr/bin/keyless"
install -Dm644 packaging/linux/keyless.desktop -t "$usr/share/applications/"
install -Dm644 assets/keyless.svg -t "$usr/share/icons/hicolor/scalable/apps/"
install -Dm644 packaging/linux/70-keyless.rules -t "$usr/lib/udev/rules.d/"
# Debian and its derivatives build uinput as a module that nothing loads at boot. Without
# it, /dev/uinput stays root-only. Ubuntu builds it in, where this does nothing.
mkdir -p "$usr/lib/modules-load.d" && echo uinput > "$usr/lib/modules-load.d/keyless.conf"

# AppStream metadata for software centers, with one <release> per version in CHANGELOG.md.
metainfo="$usr/share/metainfo/io.github.mrlahmar.Keyless.metainfo.xml"
mkdir -p "$(dirname "$metainfo")"
releases=$(sed -n 's/^## \[\([0-9][^]]*\)\] - \([0-9-]*\).*/\1 \2/p' CHANGELOG.md |
    while read -r v d; do
        case "$v" in
            *-*) printf '    <release version="%s" date="%s" type="development">\n' "$(echo "$v" | sed 's/-/~/')" "$d" ;;
            *) printf '    <release version="%s" date="%s">\n' "$v" "$d" ;;
        esac
        printf '      <url type="details">https://github.com/mrlahmar/keyless/releases/tag/v%s</url>\n' "$v"
        printf '    </release>\n'
    done)
awk -v r="$releases" '$0 == "@RELEASES@" { print r; next } { print }' \
    packaging/linux/io.github.mrlahmar.Keyless.metainfo.xml > "$metainfo"
chmod 644 "$metainfo"
if command -v appstreamcli >/dev/null; then
    appstreamcli validate --no-net "$metainfo"
else
    echo "warning: appstreamcli not installed: not validating the AppStream metadata" >&2
fi

# Public key of the apt repository (see docs/LINUX.md, apt repository). The .deb adds the
# repository with it, so updates come through the system updater.
key=packaging/linux/keyless.asc
if [ -f "$key" ]; then
    install -Dm644 "$key" -t "$usr/share/keyrings/"
else
    echo "warning: $key missing: the .deb won't add the apt repository" >&2
fi

# .deb: Debian, Ubuntu, Mint, Pop!_OS and others. Installs the udev rule and applies it.
deb="$stage/deb"
mkdir -p "$deb/DEBIAN"
cp -a "$usr" "$deb/"
cat > "$deb/DEBIAN/control" <<EOF
Package: keyless
Version: $debversion
Architecture: amd64
Maintainer: Keyless <https://github.com/mrlahmar/keyless/issues>
Depends: libc6 (>= 2.36), libfontconfig1, udev
Section: utils
Priority: optional
Homepage: https://github.com/mrlahmar/keyless
Description: Pause the keyboard while the mouse keeps working
 Keyless pauses the physical keyboard so you can clean it, rest your hands on it
 or keep a cat off it. The mouse keeps working.
EOF
cat > "$deb/DEBIAN/postinst" <<'EOF'
#!/bin/sh
set -e
# Give the user at the screen access to keyboards and /dev/uinput right away. Load uinput
# first: the rule applies to /dev/uinput only once the module is loaded.
if [ "$1" = configure ] && command -v udevadm >/dev/null; then
    modprobe uinput 2>/dev/null || true
    udevadm control --reload-rules || true
    udevadm trigger --subsystem-match=input --subsystem-match=misc || true
fi
# Add the apt repository, so updates come with system updates. Left alone when the
# repository is already set up, in this file or another.
list=/etc/apt/sources.list.d/keyless.sources
if [ "$1" = configure ] && [ -f /usr/share/keyrings/keyless.asc ] && [ ! -e "$list" ] &&
    ! grep -rqs "mrlahmar.github.io/keyless/apt" /etc/apt/sources.list /etc/apt/sources.list.d/; then
    cat > "$list" <<SOURCES
Types: deb
URIs: https://mrlahmar.github.io/keyless/apt
Suites: @SUITE@
Components: main
Signed-By: /usr/share/keyrings/keyless.asc
SOURCES
fi
EOF
sed -i "s/@SUITE@/$suite/" "$deb/DEBIAN/postinst"
cat > "$deb/DEBIAN/postrm" <<'EOF'
#!/bin/sh
set -e
if [ "$1" = remove ] && command -v udevadm >/dev/null; then
    udevadm control --reload-rules || true
fi
# dpkg removes the key; remove the repository it signs.
if [ "$1" = remove ] || [ "$1" = purge ]; then
    rm -f /etc/apt/sources.list.d/keyless.sources
fi
EOF
chmod 755 "$deb/DEBIAN/postinst" "$deb/DEBIAN/postrm"
dpkg-deb --build --root-owner-group "$deb" "$dist/keyless_${version}_amd64.deb"

# AppImage: any distro. It can't install the udev rule; Keyless explains how on first start.
if [ -n "${APPIMAGETOOL:-}" ]; then
    app="$stage/Keyless.AppDir"
    mkdir -p "$app"
    cp -a "$usr" "$app/"
    rm -rf "$app/usr/lib/udev" "$app/usr/lib/modules-load.d" "$app/usr/share/keyrings"
    install -Dm644 packaging/linux/70-keyless.rules -t "$app/usr/share/keyless/"
    ln -s usr/lib/keyless/keyless "$app/AppRun"
    cp packaging/linux/keyless.desktop assets/keyless.svg "$app/"
    ln -s keyless.svg "$app/.DirIcon"
    ARCH=x86_64 "$APPIMAGETOOL" --no-appstream "$app" "$dist/Keyless-$version-x86_64.AppImage"
else
    echo "warning: APPIMAGETOOL not set: skipping the AppImage" >&2
fi

(cd "$dist" && sha256sum keyless_*.deb Keyless-*.AppImage 2>/dev/null > SHA256SUMS-linux.txt || true)
ls -l "$dist"
