# Measures how long LunarTune takes to put a window on the screen.
#
# The app writes every startup step to %USERPROFILE%\.lunartune\startup.log,
# each one prefixed with the milliseconds since the app started. This script
# starts the app, waits for its window, and prints both the wall-clock time
# and the app's own timeline.
#
# Usage: scripts\measure_startup.ps1 [-Runs 3]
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
  $candidate = Join-Path (Split-Path -Parent $here) "build\installer\windows\x64\LunarTune.exe"
  if (Test-Path $candidate) {
    $Launcher = $candidate
  }
}

if (-not $Launcher -or -not (Test-Path $Launcher)) {
  Write-Error "Pass the path to LunarTune.exe with -Launcher, or build one first."
  exit 2
}

$Log = Join-Path $env:USERPROFILE ".lunartune\startup.log"

function Get-Timeline {
  if (-not (Test-Path $Log)) { return @() }
  $lines = @()
  foreach ($line in Get-Content $Log) {
    if ($line -match '^\[\+(\d+)ms\]\s*(.*)$') {
      $lines += [pscustomobject]@{ Ms = [int]$Matches[1]; Step = $Matches[2] }
    }
  }
  return $lines
}

for ($run = 1; $run -le $Runs; $run++) {
  if (Test-Path $Log) { Remove-Item $Log -Force -ErrorAction SilentlyContinue }

  $timer = [System.Diagnostics.Stopwatch]::StartNew()
  $process = Start-Process -FilePath $Launcher -PassThru

  $appeared = $null
  while ($timer.ElapsedMilliseconds -lt 120000) {
    if ($process.HasExited) { break }
    if ($process.MainWindowHandle -ne 0) {
      $appeared = $timer.ElapsedMilliseconds
      break
    }
    Start-Sleep -Milliseconds 100
  }

  if ($null -ne $appeared) {
    Write-Host "run ${run}: window up after $appeared ms"
  } else {
    Write-Host "run ${run}: NO WINDOW (app exited after $($timer.ElapsedMilliseconds) ms)"
  }

  foreach ($entry in Get-Timeline) {
    Write-Host ("    {0,8} ms  {1}" -f $entry.Ms, $entry.Step)
  }

  if (-not $process.HasExited) {
    Stop-Process -Id $process.Id -Force -ErrorAction SilentlyContinue
  }
  Start-Sleep -Seconds 1
}
