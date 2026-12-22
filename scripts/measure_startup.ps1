# Measures how long LunarTune takes to put a window on the screen.
#
# The app writes every startup step to %USERPROFILE%\.lunartune\startup.log,
# each one prefixed with the milliseconds since the app started. The step
# "first frame drawn" is the moment the window actually became visible, so
# that is what this script waits for.
#
# Usage: scripts\measure_startup.ps1 [-Runs 3] [-Launcher "C:\path\LunarTune.exe"]
#
# The app is closed again once the measurement is done; this measures startup,
# not runtime.

param(
  [int]$Runs = 3,
  [string]$Launcher = ""
)

$ErrorActionPreference = "Stop"

if (-not $Launcher) {
  $here = Split-Path -Parent $MyInvocation.MyCommand.Path
  $root = Split-Path -Parent $here
  $candidates = @(
    (Join-Path $root "desktop\build\compose\binaries\main\app\x64\LunarTune.exe"),
    (Join-Path $root "build\installer\windows\x64\LunarTune.exe"),
    (Join-Path $root "desktop\build\compose\binaries\main\app\LunarTune.exe")
  )
  foreach ($candidate in $candidates) {
    if (Test-Path $candidate) { $Launcher = $candidate; break }
  }
}

if (-not $Launcher -or -not (Test-Path $Launcher)) {
  Write-Error "Pass the path to LunarTune.exe with -Launcher, or build one first."
  exit 2
}

$Log = Join-Path $env:USERPROFILE ".lunartune\startup.log"

function Get-Timeline {
  if (-not (Test-Path $Log)) { return @() }
  $entries = @()
  foreach ($line in Get-Content $Log -ErrorAction SilentlyContinue) {
    if ($line -match '^\[\+(\d+)ms\]\s*(.*)$') {
      $entries += [pscustomobject]@{ Ms = [int]$Matches[1]; Step = $Matches[2] }
    }
  }
  return $entries
}

function Stop-LunarTune {
  # The jpackage launcher has no window of its own; the window belongs to the
  # JVM it starts, so both are looked for by name.
  Get-Process -ErrorAction SilentlyContinue |
    Where-Object { $_.MainWindowTitle -like "*LunarTune*" } |
    ForEach-Object { Stop-Process -Id $_.Id -Force -ErrorAction SilentlyContinue }
  Get-Process -ErrorAction SilentlyContinue |
    Where-Object { $_.ProcessName -like "LunarTune*" -or $_.ProcessName -eq "java" } |
    ForEach-Object { Stop-Process -Id $_.Id -Force -ErrorAction SilentlyContinue }
}

for ($run = 1; $run -le $Runs; $run++) {
  if (Test-Path $Log) { Remove-Item $Log -Force -ErrorAction SilentlyContinue }

  $timer = [System.Diagnostics.Stopwatch]::StartNew()
  $process = Start-Process -FilePath $Launcher -PassThru

  $appeared = $null
  while ($timer.ElapsedMilliseconds -lt 120000) {
    if (Test-Path $Log) {
      $content = Get-Content $Log -Raw -ErrorAction SilentlyContinue
      if ($content -and $content -match "first frame drawn") {
        $appeared = $timer.ElapsedMilliseconds
        break
      }
    }
    if ($process.HasExited) { break }
    Start-Sleep -Milliseconds 100
  }

  if ($null -ne $appeared) {
    Write-Host "run ${run}: first frame after $appeared ms"
  } else {
    Write-Host "run ${run}: NO FIRST FRAME (app exited after $($timer.ElapsedMilliseconds) ms)"
  }

  foreach ($entry in Get-Timeline) {
    Write-Host ("    {0,8} ms  {1}" -f $entry.Ms, $entry.Step)
  }

  Stop-LunarTune
  if (-not $process.HasExited) {
    Stop-Process -Id $process.Id -Force -ErrorAction SilentlyContinue
  }
  Start-Sleep -Seconds 1
}
