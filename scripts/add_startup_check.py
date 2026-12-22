#!/usr/bin/env python3
"""Insert the "Verify the app can start" step into the desktop workflows.

The launch check proves the packaged runtime is sound. It does not prove the
app can start: the library database once refused to open a second time, the
exception left main, and the launcher reported it as "Failed to launch JVM" --
a build every CI job was perfectly happy with. The startup check runs the
app's own startup without opening a window.
"""

from __future__ import annotations

import sys
from pathlib import Path

POWERSH_STEP = '''
      # The launch check proves the runtime is sound. The startup check runs
      # the app's own startup -- the preferences, the library database and the
      # whole view model -- without opening a window, so a build that cannot
      # start is caught here instead of on a user's machine.
      - name: Verify the app can start
        shell: pwsh
        run: |
          $appRoot = Get-ChildItem "desktop/build/compose/binaries/main/app" -Directory -ErrorAction Stop | Select-Object -First 1
          $exe = Get-ChildItem $appRoot.FullName -Filter "*.exe" | Select-Object -First 1
          $marker = Join-Path (Get-Location) "startup-check.txt"
          $out = Join-Path $env:RUNNER_TEMP "lunartune-startup-check.out"
          $err = Join-Path $env:RUNNER_TEMP "lunartune-startup-check.err"
          Remove-Item $marker -ErrorAction SilentlyContinue
          $arg = '--startup-check="' + $marker + '"'
          $p = Start-Process -FilePath $exe.FullName -ArgumentList $arg -PassThru -RedirectStandardOutput $out -RedirectStandardError $err -WindowStyle Hidden
          if (-not $p.WaitForExit(120000)) {
            $p.Kill()
            throw "Packaged launcher did not finish the startup check within 120s"
          }
          Write-Host "exit=$($p.ExitCode)"
          Get-Content $out -ErrorAction SilentlyContinue
          Get-Content $err -ErrorAction SilentlyContinue
          if ($p.ExitCode -ne 0) { throw "Packaged launcher exited with $($p.ExitCode) on the startup check" }
          if (-not (Test-Path $marker)) { throw "Startup check marker missing: the app never reached its own startup" }
          $report = Get-Content $marker -Raw
          Write-Host "Startup check: $report"
          if ($report -notlike 'LUNARTUNE_STARTUP_CHECK_OK*') { throw "Unexpected startup check report: $report" }
          if ($report -notmatch 'library=ok') { throw "The library database cannot be opened twice: $report" }
          if ($report -notmatch 'viewModel=ok') { throw "The app cannot start: $report" }
          Remove-Item $marker -ErrorAction SilentlyContinue
'''

BASH_STEP = '''
      # The launch check proves the runtime is sound. The startup check runs
      # the app's own startup -- the preferences, the library database and the
      # whole view model -- without opening a window, so a build that cannot
      # start is caught here instead of on a user's machine.
      - name: Verify the app can start
        run: |
          app_root=$(find desktop/build/compose/binaries/main/app -maxdepth 1 -mindepth 1 -type d | head -n1)
          launcher=$(find "$app_root/bin" -type f -name "LunarTune" | head -n1)
          if [ -z "$launcher" ]; then echo "No launcher found"; exit 1; fi
          chmod +x "$launcher"
          marker="$(pwd)/startup-check.txt"
          rm -f "$marker"
          "$launcher" "--startup-check=$marker" 2>&1 || true
          if [ ! -f "$marker" ]; then
            echo "ERROR: Startup check marker missing - the app never reached its own startup"
            exit 1
          fi
          report=$(cat "$marker")
          echo "Startup check: $report"
          if ! echo "$report" | grep -q "LUNARTUNE_STARTUP_CHECK_OK"; then
            echo "ERROR: Unexpected startup check report: $report"
            exit 1
          fi
          if ! echo "$report" | grep -q "library=ok"; then
            echo "ERROR: The library database cannot be opened twice: $report"
            exit 1
          fi
          if ! echo "$report" | grep -q "viewModel=ok"; then
            echo "ERROR: The app cannot start: $report"
            exit 1
          fi
          rm -f "$marker"
'''

POWERSH_ANCHOR = '''          if ($report -notmatch 'prefs=ok') { throw "The packaged runtime cannot use the preferences store: $report" }
          Remove-Item $marker -ErrorAction SilentlyContinue
'''

BASH_ANCHOR = '''          if ! echo "$report" | grep -qE "build=[0-9a-f]{6,}"; then
            echo "ERROR: Launch check did not report a build commit: $report"
            exit 1
          fi
          rm -f "$marker"
'''


def insert(path: Path, anchor: str, step: str) -> None:
    text = path.read_text(encoding="utf-8")
    if step in text:
        print(f"{path}: already has this startup check")
        return
    count = text.count(anchor)
    if count != 1:
        raise SystemExit(f"{path}: anchor found {count} times, expected exactly one")
    path.write_text(text.replace(anchor, anchor + step), encoding="utf-8")
    print(f"{path}: startup check inserted")


def main() -> int:
    root = Path(".github/workflows")
    insert(root / "release.yml", POWERSH_ANCHOR, POWERSH_STEP)
    insert(root / "desktop-windows.yml", POWERSH_ANCHOR, POWERSH_STEP)
    insert(root / "release.yml", BASH_ANCHOR, BASH_STEP)
    insert(root / "desktop-linux.yml", BASH_ANCHOR, BASH_STEP)
    return 0


if __name__ == "__main__":
    sys.exit(main())
