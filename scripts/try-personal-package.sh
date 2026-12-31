#!/bin/sh
# Installs the personal edition's package on a system that has never seen it, starts its server and removes it (V0.15.21).
# Run as root in a container that is thrown away, with the folder of the package:
#
#   docker run --rm -v "$PWD:/work:ro" fedora:43 sh /work/scripts/try-personal-package.sh /work/dist-personal-ci
set -eu
folder="$1"
if command -v dnf > /dev/null 2>&1; then
  dnf install -y "$folder"/RepoMemo-Personal_*.rpm
  remove="dnf remove -y repo-memo"
else
  export DEBIAN_FRONTEND=noninteractive
  apt-get update
  apt-get install -y --no-install-recommends "$folder"/RepoMemo-Personal_*.deb
  remove="apt-get remove -y repo-memo"
fi
for program in repomemo-desktop repomemo-server; do
  if ldd "/usr/bin/$program" | grep "not found"; then echo "$program lacks a library"; exit 1; fi
done
# The tray's library is loaded by name when the app starts, so ldd does not show it.
ldconfig -p | grep -q 'appindicator3\.so\.1' || { echo "the package does not bring the tray's library"; exit 1; }

printf 'a-secret-for-this-try-only-0123456789abcdef' > /tmp/bootstrap
export REPOMEMO_PROFILE=personal REPOMEMO_SERVER_ADDR=127.0.0.1:3199 REPOMEMO_SERVER_DATA_DIR=/tmp/personal REPOMEMO_BOOTSTRAP_SECRET_FILE=/tmp/bootstrap
cd /tmp
repomemo-server &
server=$!
for second in $(seq 1 60); do
  if repomemo-server --health 2> /dev/null; then break; fi
  sleep 1
done
repomemo-server --health
kill "$server"
wait "$server" || true

$remove
[ ! -e /usr/bin/repomemo-server ] && [ ! -e /usr/bin/repomemo-desktop ] || { echo "removing it left a program"; exit 1; }
[ -d /tmp/personal ] || { echo "removing it took the data"; exit 1; }
echo "installed, answered and removed"
