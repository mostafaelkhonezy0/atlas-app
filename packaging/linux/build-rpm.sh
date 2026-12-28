#!/usr/bin/env bash
# Builds an RPM of atlas from this tree, for the machine it runs on (x86_64 or aarch64).
# Usage: packaging/linux/build-rpm.sh
# Output: target/linux-rpm/rpmbuild/RPMS/<arch>/atlas-<version>-1[.dist].<arch>.rpm
#
# Needs rpmbuild (package rpm-build on Fedora/RHEL) and a working cargo release build.
set -euo pipefail

ROOT="$(cd "$(dirname "$(readlink -f "$0")")/../.." && pwd)"
cd "$ROOT"

VER="$(sed -n 's/^version = "\(.*\)"/\1/p' Cargo.toml | head -n1)"
# RPM orders a pre-release before the final release with '~' (1.3.0~beta.1 < 1.3.0).
RPMVER="${VER/-/\~}"

cargo build --release --locked -p rf-app --bin atlas

TOP="$ROOT/target/linux-rpm/rpmbuild"
rm -rf "$TOP"
mkdir -p "$TOP"/{BUILD,BUILDROOT,RPMS,SOURCES,SPECS,SRPMS}
install -m 755 target/release/atlas "$TOP/SOURCES/atlas"
install -m 644 packaging/linux/atlas.desktop "$TOP/SOURCES/atlas.desktop"
install -m 644 crates/rf-app/assets/atlas.png "$TOP/SOURCES/atlas.png"
install -m 644 crates/rf-app/assets/atlas.svg "$TOP/SOURCES/atlas.svg"
install -m 644 packaging/linux/copyright "$TOP/SOURCES/copyright"
cp packaging/linux/atlas.spec "$TOP/SPECS/atlas.spec"

RPMBUILD_EXTRA=()
if [ -n "${RPM_DIST:-}" ]; then
  RPMBUILD_EXTRA=(--define "dist $RPM_DIST")
fi
rpmbuild -bb \
  --define "_topdir $TOP" \
  --define "rfver $RPMVER" \
  "${RPMBUILD_EXTRA[@]}" \
  "$TOP/SPECS/atlas.spec"

find "$TOP/RPMS" -name '*.rpm' -print
