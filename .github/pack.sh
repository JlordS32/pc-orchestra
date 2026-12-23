set -euo pipefail
target=$1
name=$2
built=target/$target/release
folder="PC Orchestra"
mkdir -p packed "$folder"
cp LICENSE assets/FONT-LICENSE.txt assets/third-party-licenses.txt docs/read-me-first.txt "$folder/"

case $name in
windows)
  cp $built/pc-orchestra.exe "$folder/"
  7z a "packed/pc-orchestra-$name.zip" "$folder"
  ;;
linux)
  cp $built/pc-orchestra assets/icon.png assets/pc-orchestra.desktop assets/install.sh "$folder/"
  tar czf "packed/pc-orchestra-$name.tar.gz" "$folder"
  ;;
mac-*)
  app="$folder/PC Orchestra.app/Contents"
  mkdir -p "$app/MacOS" "$app/Resources"
  cp $built/pc-orchestra "$app/MacOS/"
  version=$(grep -m1 '^version' Cargo.toml | cut -d'"' -f2)
  sed "s/VERSION/$version/" assets/Info.plist > "$app/Info.plist"
  mkdir icon.iconset
  for size in 16 32 128 256; do
    sips -z $size $size assets/icon.png --out icon.iconset/icon_${size}x$size.png
    sips -z $((size * 2)) $((size * 2)) assets/icon.png --out icon.iconset/icon_${size}x$size@2x.png
  done
  iconutil -c icns icon.iconset -o "$app/Resources/icon.icns"
  codesign --force --deep --sign - "$folder/PC Orchestra.app"
  ditto -c -k --keepParent "$folder" "packed/pc-orchestra-$name.zip"
  ;;
esac
