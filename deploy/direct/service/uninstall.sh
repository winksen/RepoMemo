#!/bin/sh
# Removes the systemd service of RepoMemo (V0.15.10). Run it as root:
#
#   sudo sh service/uninstall.sh                    stops and removes the service; the program files and the data stay
#   sudo sh service/uninstall.sh --remove-program   also removes the releases in /opt and the link to them
#
# The data (/var/lib/repomemo), the settings with their secrets (/etc/repomemo) and the user that owns them are never
# removed by this script. Remove them yourself when you are sure you do not need them.
#
# Options: --prefix DIR (default /opt), --remove-program.
set -eu

prefix="/opt"
program=no

say() { echo "uninstall: $*"; }
fail() { echo "uninstall: $*" >&2; exit 1; }

while [ $# -gt 0 ]; do
  case "$1" in
    --prefix) [ $# -ge 2 ] || fail "--prefix needs a folder"; prefix="$2"; shift 2 ;;
    --remove-program) program=yes; shift ;;
    -h|--help) sed -n '2,10p' "$0" | sed 's/^# \{0,1\}//'; exit 0 ;;
    *) fail "unknown argument: $1 (try --help)" ;;
  esac
done

[ "$(id -u)" = "0" ] || fail "run this as root (sudo sh service/uninstall.sh)"
command -v systemctl > /dev/null 2>&1 || fail "systemd is not here (no systemctl); this script is for systemd hosts"

unit="/etc/systemd/system/repomemo.service"
if [ -e "$unit" ]; then
  systemctl disable --now repomemo > /dev/null 2>&1 || fail "the service could not be stopped: systemctl status repomemo"
  rm -f "$unit"
  systemctl daemon-reload
  say "the service repomemo is removed"
else
  say "the service repomemo is not installed"
fi

if [ "$program" = yes ]; then
  [ ! -L "$prefix/repomemo" ] || rm -f "$prefix/repomemo"
  # Only folders that hold a release: a name that merely begins alike is left alone.
  for release in "$prefix"/repomemo-*; do
    if [ -f "$release/VERSION" ] && [ -x "$release/bin/repomemo-server" ]; then
      rm -rf "$release"
      say "removed $release"
    fi
  done
fi
say "the data in /var/lib/repomemo and the settings in /etc/repomemo were not touched"
