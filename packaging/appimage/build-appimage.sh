#!/bin/bash

# Exit on first failure
set -e

if [ ! -f build-appimage.sh ] ; then
    echo Run from the "gossip/packaging/appimage" directory
    exit 1
fi

DIR=$(readlink -f $(dirname $0))

cleanup() {
    cd "$DIR"
}
trap cleanup EXIT

cd ../..

RUSTFLAGS="-C target-cpu=native --cfg tokio_unstable"
cargo build --features=lang-cjk,appimage --release

cd target/
rm -rf ./appimage
mkdir -p appimage
cd appimage/

# Build AppDir
mkdir -p AppDir/usr/bin/
mkdir -p AppDir/usr/lib/
mkdir -p AppDir/usr/share/applications/
mkdir -p AppDir/usr/share/icons/hicolor/scalable/apps/
mkdir -p AppDir/usr/share/icons/hicolor/256x256/apps/
mkdir -p AppDir/usr/share/icons/hicolor/128x128/apps/
mkdir -p AppDir/usr/share/icons/hicolor/64x64/apps/
mkdir -p AppDir/usr/share/icons/hicolor/32x32/apps/
mkdir -p AppDir/usr/share/icons/hicolor/16x16/apps/
cp ../release/gossip AppDir/usr/bin/gossip
strip AppDir/usr/bin/gossip
cp ../../logo/gossip.png AppDir/usr/share/icons/hicolor/128x128/apps/gossip.png
cp ../../logo/gossip.svg AppDir/usr/share/icons/hicolor/scalable/apps/gossip.svg
cp ../../packaging/debian/gossip.desktop AppDir/usr/share/applications/gossip.desktop
ln -s usr/bin/gossip AppDir/AppRun
ln -s gossip.png AppDir/.DirIcon
ln -s usr/share/applications/gossip.desktop AppDir/gossip.desktop
ln -s usr/share/icons/hicolor/128x128/apps/gossip.png AppDir/gossip.png

# Get appimagetool.
#
# The "continuous" release is replaced in place by its maintainers and publishes
# no checksum. The one below is of the build that was current when this was
# written, so a download that silently changed is rejected. To move to a newer
# build, download it, check it, and update the checksum.
APPIMAGETOOL=appimagetool-x86_64.AppImage
APPIMAGETOOL_SHA256=b90f4a8b18967545fda78a445b27680a1642f1ef9488ced28b65398f2be7add2
wget "https://github.com/AppImage/AppImageKit/releases/download/continuous/$APPIMAGETOOL"
echo "$APPIMAGETOOL_SHA256  $APPIMAGETOOL" | sha256sum --check --
chmod a+x appimagetool-x86_64.AppImage

# Use appimagetool to build the AppImage
./appimagetool-x86_64.AppImage AppDir

# Bundle for portable mode
mkdir -p gossip-x86_64.AppImage.home/.local/share
tar cvf - gossip-x86_64.AppImage gossip-x86_64.AppImage.home | gzip -c > gossip-x86_64.AppImage.tar.gz

echo "Portable AppImage is at ../../target/appimage/gossip-x86_64.AppImage.tar.gz"

exit 0
