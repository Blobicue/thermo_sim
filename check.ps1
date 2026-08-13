# THERMO_SIM Standalone Verification Harness
#
# Runs cargo test --release and verifies 100% physical refusal unit test compliance.

Set-Location $PSScriptRoot
$scriptPid = $PID

Write-Host ""
Write-Host "=== THERMO_SIM PHYSICAL SIMULATOR GATE ===" -ForegroundColor Cyan

$cargoLogFile = "cargo_test_${scriptPid}.log"
cargo test --release *> $cargoLogFile
$cargoExit = $LASTEXITCODE

if ($cargoExit -ne 0) {
    Write-Host "  FAIL: thermo_sim unit tests failed" -ForegroundColor Red
    Get-Content $cargoLogFile -ErrorAction SilentlyContinue | Select-String -Pattern "FAILED|error" | ForEach-Object { "    $_" }
    Remove-Item $cargoLogFile -Force -ErrorAction SilentlyContinue
    exit 1
} else {
    $testCount = 0
    Get-Content $cargoLogFile -ErrorAction SilentlyContinue | ForEach-Object {
        if ($_ -match "running (\d+) tests") { $testCount += [int]$Matches[1] }
    }
    Write-Host "  ok: $testCount physical refusal unit tests passed (100% compliance)" -ForegroundColor Green
    Remove-Item $cargoLogFile -Force -ErrorAction SilentlyContinue
}

Write-Host ""
Write-Host "ALL THERMO_SIM PHYSICAL GATES PASS" -ForegroundColor Green
exit 0
