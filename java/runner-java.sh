#!/usr/bin/env bash
# Select the runner's preinstalled JDK. No package download is needed for Java.
set -euo pipefail
for candidate in "${JAVA_HOME_25_X64:-}" "${JAVA_HOME_25_ARM64:-}" "${JAVA_HOME:-}"; do
  if [ -n "$candidate" ] && command -v cygpath >/dev/null 2>&1; then
    candidate=$(cygpath -u "$candidate")
  fi
  if [ -n "$candidate" ] && [ -x "$candidate/bin/javac" ]; then
    version=$("$candidate/bin/javac" -version 2>&1)
    version=${version#javac }
    if [ "${version%%.*}" -ge 22 ]; then
      if command -v cygpath >/dev/null 2>&1; then candidate=$(cygpath -m "$candidate"); fi
      echo "$candidate/bin" >> "$GITHUB_PATH"
      echo "JAVA_HOME=$candidate" >> "$GITHUB_ENV"
      exit 0
    fi
  fi
done
echo '::error::This runner needs a preinstalled JDK 22 or newer (JAVA_HOME_25_X64, JAVA_HOME_25_ARM64, or JAVA_HOME).'
exit 1
