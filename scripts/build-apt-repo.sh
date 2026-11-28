#!/bin/sh
# Builds the apt repository served at https://mrlahmar.github.io/keyless/apt from the
# released .deb files. Rebuilt from scratch on every run; nothing is kept between runs.
#   sh scripts/build-apt-repo.sh <folder with keyless_*.deb> <output folder>
# Channels: "stable" gets final releases, "testing" every release. Each keeps the newest 3.
# Signs with the gpg secret key of packaging/linux/keyless.asc, which must be imported.
# Needs apt-ftparchive (apt-utils), dpkg-deb, gpg, appstreamcli and rsvg-convert.
set -eu
[ $# -eq 2 ] || { echo "usage: $0 <deb folder> <output folder>" >&2; exit 2; }
root=$(cd "$(dirname "$0")/.." && pwd)
debs=$(cd "$1" && pwd)
out=$2
url=https://mrlahmar.github.io/keyless/apt
keep=3
pool=pool/main/k/keyless

key="$root/packaging/linux/keyless.asc"
fpr=$(gpg --show-keys --with-colons "$key" | awk -F: '$1 == "fpr" { print $10; exit }')
gpg --list-secret-keys "$fpr" >/dev/null 2>&1 ||
    { echo "the secret key for $key ($fpr) is not imported" >&2; exit 1; }

work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT

# "version file" for every package, oldest first. sort -V orders 0.2.0~rc.1 before 0.2.0,
# as apt does.
for f in "$debs"/keyless_*_amd64.deb; do
    [ -f "$f" ] || continue
    printf '%s %s\n' "$(dpkg-deb -f "$f" Version)" "$f"
done | sort -V -k1,1 > "$work/all"
grep -v '~' "$work/all" | tail -n "$keep" > "$work/stable" || true
tail -n "$keep" "$work/all" > "$work/testing"

rm -rf "$out"
mkdir -p "$out/$pool"
cat "$work/stable" "$work/testing" | sort -u | while read -r _ f; do
    cp "$f" "$out/$pool/"
done
cp "$key" "$out/keyless.asc"

# Icons for software centers, rendered from the app icon. Sizes and names follow
# appstream-generator, which is what apt and the AppStream tools expect.
mkdir -p "$work/icons"
for size in 48x48:48 64x64:64 64x64@2:128 128x128:128 128x128@2:256; do
    name=${size%%:*} px=${size#*:}
    mkdir -p "$work/icons/$name"
    rsvg-convert -w "$px" -h "$px" "$root/assets/keyless.svg" -o "$work/icons/$name/keyless_keyless.png"
done
# Also served as plain files: Ubuntu's App Center shows only icons it can download by URL.
for px in 128 256; do
    rsvg-convert -w "$px" -h "$px" "$root/assets/keyless.svg" -o "$work/keyless-$px.png"
    install -Dm644 "$work/keyless-$px.png" "$out/icons/keyless-$px.png"
done

for suite in stable testing; do
    dist="$out/dists/$suite"
    bin="$dist/main/binary-amd64"
    mkdir -p "$bin"

    # Package index of this channel's files only. Filename paths point into the shared pool.
    rm -rf "$work/tree" && mkdir -p "$work/tree/$pool"
    while read -r _ f; do cp "$f" "$work/tree/$pool/"; done < "$work/$suite"
    (cd "$work/tree" && apt-ftparchive packages pool) > "$bin/Packages"
    gzip -9kn "$bin/Packages"

    # AppStream (DEP-11) data from the newest package's metainfo: the App Center page.
    newest=$(tail -n 1 "$work/$suite" | cut -d' ' -f2-)
    if [ -n "$newest" ]; then
        dep11="$dist/main/dep11"
        mkdir -p "$dep11"
        rm -rf "$work/deb" && dpkg-deb -x "$newest" "$work/deb"
        appstreamcli convert --format=yaml \
            "$work/deb/usr/share/metainfo/io.github.mrlahmar.Keyless.metainfo.xml" "$work/meta.yml"
        awk -v suite="$suite" -v url="$url" '
            /^Version: / && !done_header { print; print "Origin: keyless-" suite; done_header = 1; next }
            /^ID: / {
                print; print "Package: keyless"
                print "Icon:"
                print "  stock: keyless"
                print "  cached:"
                n = split("48:1:48 64:1:64 64:2:128 128:1:128 128:2:256", s, " ")
                for (i = 1; i <= n; i++) {
                    split(s[i], p, ":")
                    print "  - name: keyless_keyless.png"
                    print "    width: " p[1]
                    print "    height: " p[1]
                    if (p[2] > 1) print "    scale: " p[2]
                }
                print "  remote:"
                for (px = 128; px <= 256; px *= 2) {
                    print "  - url: " url "/icons/keyless-" px ".png"
                    print "    width: " px
                    print "    height: " px
                }
                next
            }
            { print }' "$work/meta.yml" > "$dep11/Components-amd64.yml"
        # apt checks the unpacked file against Release, so keep both forms, as Ubuntu does.
        gzip -9kn "$dep11/Components-amd64.yml"
        for dir in "$work/icons"/*; do
            tar -C "$dir" --owner=0 --group=0 --numeric-owner -cf \
                "$dep11/icons-$(basename "$dir").tar" keyless_keyless.png
            gzip -9kn "$dep11/icons-$(basename "$dir").tar"
        done
    fi

    (cd "$dist" && apt-ftparchive \
        -o APT::FTPArchive::Release::Origin=Keyless \
        -o APT::FTPArchive::Release::Label=Keyless \
        -o APT::FTPArchive::Release::Suite="$suite" \
        -o APT::FTPArchive::Release::Codename="$suite" \
        -o APT::FTPArchive::Release::Architectures=amd64 \
        -o APT::FTPArchive::Release::Components=main \
        -o APT::FTPArchive::Release::Description="Keyless, $suite channel" \
        release . > "$work/Release")
    mv "$work/Release" "$dist/Release"
    gpg --batch --yes --local-user "$fpr" --clearsign -o "$dist/InRelease" "$dist/Release"
    gpg --batch --yes --local-user "$fpr" --armor --detach-sign -o "$dist/Release.gpg" "$dist/Release"

    echo "$suite: $(cut -d' ' -f1 "$work/$suite" | tr '\n' ' ')"
done
