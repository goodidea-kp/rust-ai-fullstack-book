#!/usr/bin/env bash
set -euo pipefail

# Try to run wasm-bindgen-test with Firefox (geckodriver). If unavailable, fall back to Safari.
find_geckodriver() {
  if command -v geckodriver >/dev/null 2>&1; then
    command -v geckodriver
    return 0
  fi
  # Try wasm-pack cache path on macOS
  if [ -d "${HOME}/Library/Caches/.wasm-pack" ]; then
    # Pick the first geckodriver found in cache
    local candidate
    candidate="$(/bin/ls -1d "${HOME}/Library/Caches/.wasm-pack"/geckodriver-*/geckodriver 2>/dev/null | head -n1 || true)"
    if [ -n "${candidate:-}" ] && [ -x "$candidate" ]; then
      echo "$candidate"
      return 0
    fi
  fi
  return 1
}

if GD="$(find_geckodriver)"; then
  export GECKODRIVER="$GD"
  export WASM_BINDGEN_TEST_BROWSER=firefox
  export WASM_BINDGEN_TEST_HEADLESS=1
else
  # Fallback to Safari headless if geckodriver is not available
  export WASM_BINDGEN_TEST_BROWSER=safari
  export WASM_BINDGEN_TEST_HEADLESS=1
fi

exec wasm-bindgen-test-runner "$@"
