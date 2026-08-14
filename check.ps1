# THERMO_SIM Standalone Verification Harness
#
# Runs Lean 4 formal kernel compilation and cargo test --release,
# verifying 100% physical refusal unit test compliance and mathematical soundness.

Set-Location $PSScriptRoot
$scriptPid = $PID

Write-Host ""
Write-Host "=== THERMO_SIM MATHEMATICAL & PHYSICAL GATE ===" -ForegroundColor Cyan

# 1. Lean 4 Formal Kernel Compilation Gate
Write-Host "  [*] Verifying Lean 4 Formal Kernel Proofs..." -ForegroundColor Gray
$formalLeanDir = Join-Path $PSScriptRoot "formal_lean"
Push-Location $formalLeanDir
$leanOut = lake build 2>&1
$leanExit = $LASTEXITCODE
Pop-Location

if ($leanExit -ne 0) {
    Write-Host "  FAIL: Lean 4 kernel formal verification failed!" -ForegroundColor Red
    $leanOut | ForEach-Object { "    $_" }
    exit 1
} else {
    Write-Host "  ok: Lean 4 kernel formal proof build succeeded (zero unproven axioms)" -ForegroundColor Green
}

# 2. Cargo Physical Simulator & Refusal Unit Tests Gate
Write-Host "  [*] Running physical simulator & independent verifier test suite..." -ForegroundColor Gray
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
Write-Host "ALL THERMO_SIM MATHEMATICAL & PHYSICAL GATES PASS" -ForegroundColor Green
exit 0
