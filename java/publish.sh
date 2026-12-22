#!/usr/bin/env bash
# Used only by the tag-gated, protected Maven Central job.
set -euo pipefail
: "${CENTRAL_USERNAME:?Missing MAVEN_CENTRAL_USERNAME}"
: "${CENTRAL_PASSWORD:?Missing MAVEN_CENTRAL_PASSWORD}"
: "${GPG_PRIVATE_KEY:?Missing MAVEN_GPG_PRIVATE_KEY}"
: "${MAVEN_GPG_PASSPHRASE:?Missing MAVEN_GPG_PASSPHRASE}"
: "${VERSION:?Missing release version}"
export GNUPGHOME
GNUPGHOME=$(mktemp -d "${RUNNER_TEMP:?}/orbit-gpg.XXXXXX")
chmod 700 "$GNUPGHOME"
# Keep signing material confined to this job's temporary directory.
trap 'python3 -c '\''import os, shutil; shutil.rmtree(os.environ["GNUPGHOME"])'\''' EXIT
printf '%s' "$GPG_PRIVATE_KEY" | gpg --batch --import
release="target/java-central/com/ricemath/ricemath-orbit/$VERSION"
mkdir -p "$release"
cp java/pom.xml "$release/ricemath-orbit-$VERSION.pom"
for suffix in .jar -sources.jar -javadoc.jar; do
  cp "java/target/ricemath-orbit-$VERSION$suffix" "$release/"
done
for artifact in "$release"/*; do
  printf '%s' "$MAVEN_GPG_PASSPHRASE" | gpg --batch --yes --pinentry-mode loopback \
    --passphrase-fd 0 --armor --detach-sign "$artifact"
done
python3 - <<'PY'
import hashlib
import pathlib
import zipfile

root = pathlib.Path('target/java-central')
for path in sorted(root.rglob('*')):
    if path.is_file():
        data = path.read_bytes()
        for algorithm in ('md5', 'sha1', 'sha256'):
            path.with_name(path.name + '.' + algorithm).write_text(
                hashlib.new(algorithm, data).hexdigest(), encoding='ascii')
with zipfile.ZipFile('target/java-central.zip', 'w', zipfile.ZIP_DEFLATED) as archive:
    for path in sorted(root.rglob('*')):
        if path.is_file():
            archive.write(path, path.relative_to(root).as_posix())
PY
python3 java/central.py publish target/java-central.zip
