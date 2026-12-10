# THERMO_SIM Verification & Local Execution Pipeline
#
# Runs real verification gates and binaries without fabricating hardware counters:
# 1. Lean 4 + Cargo test verification harness (check.ps1)
# 2. Bit-sliced simulator execution and proof certificate generation (thermo_sim)
# 3. Native host microbenchmark execution with honest timing comparison (run_on_host_cpu)

Set-Location $PSScriptRoot

Write-Host ""
Write-Host "===============================================================================" -ForegroundColor Cyan
Write-Host "   THERMO_SIM VERIFICATION & LOCAL EXECUTION PIPELINE" -ForegroundColor Cyan
Write-Host "===============================================================================" -ForegroundColor Cyan
Write-Host ""

# Step 1: Run Verification Harness
Write-Host "[STEP 1/3] Running Verification Harness (check.ps1)..." -ForegroundColor Yellow
& (Join-Path $PSScriptRoot "check.ps1")
if ($LASTEXITCODE -ne 0) {
    Write-Host "  FAIL: Verification harness failed. Halting pipeline." -ForegroundColor Red
    exit 1
}

# Step 2: Run Bit-Sliced Simulator & Certificate Generator
Write-Host ""
Write-Host "[STEP 2/3] Running Bit-Sliced Simulator & Proof Certificate Generator..." -ForegroundColor Yellow
cargo run --release --bin thermo_sim
if ($LASTEXITCODE -ne 0) {
    Write-Host "  FAIL: thermo_sim execution failed." -ForegroundColor Red
    exit 1
}

# Step 3: Run Native Host Microbenchmark
Write-Host ""
Write-Host "[STEP 3/3] Running Native Host Microbenchmark (run_on_host_cpu)..." -ForegroundColor Yellow
cargo run --release --bin run_on_host_cpu
if ($LASTEXITCODE -ne 0) {
    Write-Host "  FAIL: run_on_host_cpu execution failed." -ForegroundColor Red
    exit 1
}

Write-Host ""
Write-Host "===============================================================================" -ForegroundColor Cyan
Write-Host "   PIPELINE COMPLETED WITH REAL MEASURED OUTPUTS" -ForegroundColor Green
Write-Host "===============================================================================" -ForegroundColor Cyan
exit 0
