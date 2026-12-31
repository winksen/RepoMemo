#!/bin/sh
# Makes the .deb and the .rpm of the server from its Linux archive (V0.15.24):
#
#   sh deploy/direct/package-linux.sh dist-server/repomemo-server-<version>-linux-x64.tar.gz dist-server
#
# A package holds the unpacked archive in /opt/repomemo-<version> and runs the archive's own service/install.sh, so a package
# and a direct install end the same: the user, the settings made once, the link /opt/repomemo and the service. Removing it runs
# service/uninstall.sh: the data and the settings stay. It needs dpkg-dev and rpm.
set -eu

archive="$1"
out="$(cd "$2" && pwd)"
base="$(basename "$archive" .tar.gz)"
case "$base" in
  repomemo-server-*-linux-x64) debian=amd64; redhat=x86_64 ;;
  repomemo-server-*-linux-arm64) debian=arm64; redhat=aarch64 ;;
  *) echo "package-linux: $archive is not a Linux archive of the server" >&2; exit 1 ;;
esac
version="${base#repomemo-server-}"
version="${version%-linux-*}"
release="/opt/repomemo-$version"
about="The RepoMemo server and its web app, as a systemd service."

work="$(mktemp -d)"
trap 'rm -rf "$work"' EXIT
mkdir -p "$work/root/opt" "$work/root/DEBIAN" "$work/shlibs/debian"
tar -xzf "$archive" -C "$work/root/opt"
mv "$work/root/opt/$base" "$work/root$release"

# In a container or an image being built there is no systemd to give the service to.
installed="if [ -d /run/systemd/system ]; then
  sh $release/service/install.sh --generate-secrets --start
else
  echo 'repomemo-server: systemd is not running here. Later: sudo sh $release/service/install.sh --generate-secrets --start'
fi"
removing="if [ -d /run/systemd/system ]; then sh $release/service/uninstall.sh; fi
if [ \"\$(readlink /opt/repomemo)\" = \"$release\" ]; then rm -f /opt/repomemo; fi"

# What the program needs from the system, read from the program: the oldest C library it runs with among others.
printf 'Source: repomemo-server\n\nPackage: repomemo-server\nArchitecture: any\n' > "$work/shlibs/debian/control"
needs="$(cd "$work/shlibs" && dpkg-shlibdeps -O "$work/root$release/bin/repomemo-server" | sed -n 's/^shlibs:Depends=//p')"
[ -n "$needs" ] || { echo "package-linux: what the server needs could not be read" >&2; exit 1; }

cat > "$work/root/DEBIAN/control" <<CONTROL
Package: repomemo-server
Version: $version
Architecture: $debian
Maintainer: RepoMemo contributors <https://github.com/winksen/RepoMemo>
Homepage: https://github.com/winksen/RepoMemo
Section: web
Priority: optional
Depends: $needs, ca-certificates
Recommends: git
Description: $about
CONTROL
printf '#!/bin/sh\nset -e\nif [ "$1" = configure ]; then\n%s\nfi\n' "$installed" > "$work/root/DEBIAN/postinst"
printf '#!/bin/sh\nset -e\nif [ "$1" = remove ]; then\n%s\nfi\n' "$removing" > "$work/root/DEBIAN/prerm"
chmod 0755 "$work/root/DEBIAN/postinst" "$work/root/DEBIAN/prerm"
# xz, which every supported dpkg reads.
dpkg-deb --root-owner-group -Zxz --build "$work/root" "$out/$base.deb"

# The program is taken as it is: not stripped, no debug package. What it needs is found by rpmbuild.
cat > "$work/server.spec" <<SPEC
%global debug_package %{nil}
%global __os_install_post %{nil}
%global _build_id_links none
Name: repomemo-server
Version: $version
Release: 1
Summary: $about
License: MIT
URL: https://github.com/winksen/RepoMemo
Requires: ca-certificates
Recommends: git
%description
$about
%install
mkdir -p %{buildroot}
cp -a $work/root/opt %{buildroot}/opt
%files
%defattr(-,root,root,-)
$release
%post
$installed
%preun
if [ "\$1" = 0 ]; then
$removing
fi
SPEC
rpmbuild -bb --target "$redhat" --define "_topdir $work/rpm" "$work/server.spec"
cp "$work"/rpm/RPMS/"$redhat"/*.rpm "$out/$base.rpm"
echo "package-linux: $base.deb and $base.rpm (needs $needs)"
