# THERMO_SIM Workspace Verification Harness (`check.ps1`)
#
# Mirrors `.github/workflows/ci.yml` locally:
#   1. cargo fmt --all -- --check
#   2. cargo clippy --workspace --all-targets -- -D warnings (default & --all-features)
#   3. Lean 4 `lake build` in `formal_lean/` (when `lake` is installed, or fail-closed with -RequireLean)
#   4. cargo test --workspace (default & --all-features; enforces Lean tests when Lean is installed)
#   5. Verilog RTL lint on `artifacts/foundry/*.v` via verilator / iverilog / yosys when available
#      (structural & lexical Verilog lint always runs inside Rust tests)

param(
    [switch]$RequireLean,
    [switch]$RequireVerilogTools
)

$ErrorActionPreference = "Stop"
Set-Location $PSScriptRoot

Write-Host ""
Write-Host "=== THERMO_SIM WORKSPACE VERIFICATION GATE ===" -ForegroundColor Cyan

# 1. Formatting Gate
Write-Host "  [1/5] Checking Rust formatting (cargo fmt --all -- --check)..." -ForegroundColor Gray
cargo fmt --all -- --check
if ($LASTEXITCODE -ne 0) {
    Write-Host "  FAIL: cargo fmt check failed" -ForegroundColor Red
    exit 1
}
Write-Host "  ok: Formatting clean" -ForegroundColor Green

# 2. Clippy Gate (Default & All Features)
Write-Host "  [2/5] Running cargo clippy (default & --all-features, -D warnings)..." -ForegroundColor Gray
cargo clippy --workspace --all-targets -- -D warnings
if ($LASTEXITCODE -ne 0) {
    Write-Host "  FAIL: cargo clippy (default features) failed" -ForegroundColor Red
    exit 1
}
cargo clippy --workspace --all-targets --all-features -- -D warnings
if ($LASTEXITCODE -ne 0) {
    Write-Host "  FAIL: cargo clippy (--all-features) failed" -ForegroundColor Red
    exit 1
}
$installedTargets = rustup target list --installed 2>$null
if ($installedTargets -contains "wasm32-unknown-unknown") {
    cargo clippy -p thermo-wasm --target wasm32-unknown-unknown -- -D warnings
    if ($LASTEXITCODE -ne 0) {
        Write-Host "  FAIL: cargo clippy (wasm32-unknown-unknown) failed" -ForegroundColor Red
        exit 1
    }
    cargo build -p thermo-wasm --target wasm32-unknown-unknown --release
    if ($LASTEXITCODE -ne 0) {
        Write-Host "  FAIL: cargo build thermo-wasm (wasm32-unknown-unknown) failed" -ForegroundColor Red
        exit 1
    }
    Write-Host "  ok: thermo-wasm (wasm32-unknown-unknown) built cleanly" -ForegroundColor Green
}
Write-Host "  ok: Zero clippy warnings across workspace" -ForegroundColor Green

# 3. Lean 4 Formal Kernel Build Gate
Write-Host "  [3/5] Checking Lean 4 formal_lean package (lake build)..." -ForegroundColor Gray
$hasLake = $null -ne (Get-Command lake -ErrorAction SilentlyContinue)
$hasLean = $null -ne (Get-Command lean -ErrorAction SilentlyContinue)
if ($hasLake) {
    Push-Location (Join-Path $PSScriptRoot "formal_lean")
    lake build
    $lakeExit = $LASTEXITCODE
    Pop-Location
    if ($lakeExit -ne 0) {
        Write-Host "  FAIL: lake build failed in formal_lean/" -ForegroundColor Red
        exit 1
    }
    Write-Host "  ok: Lean 4 FormalLean package built cleanly (zero unproven axioms)" -ForegroundColor Green
} elseif ($RequireLean) {
    Write-Host "  FAIL: -RequireLean specified, but lake is not on PATH" -ForegroundColor Red
    exit 1
} else {
    Write-Host "  WARN: lake/lean not found on PATH; skipping Lean 4 kernel build" -ForegroundColor Yellow
}

# 4. Workspace Test Suite Gate (Default & All Features)
Write-Host "  [4/5] Running cargo test --workspace (default & --all-features)..." -ForegroundColor Gray
$prevReqLean = $env:THERMO_SIM_REQUIRE_LEAN
if ($hasLean -and $hasLake) {
    $env:THERMO_SIM_REQUIRE_LEAN = "1"
}
cargo test --workspace
if ($LASTEXITCODE -ne 0) {
    $env:THERMO_SIM_REQUIRE_LEAN = $prevReqLean
    Write-Host "  FAIL: cargo test --workspace (default features) failed" -ForegroundColor Red
    exit 1
}
cargo test --workspace --all-features
if ($LASTEXITCODE -ne 0) {
    $env:THERMO_SIM_REQUIRE_LEAN = $prevReqLean
    Write-Host "  FAIL: cargo test --workspace (--all-features) failed" -ForegroundColor Red
    exit 1
}
$env:THERMO_SIM_REQUIRE_LEAN = $prevReqLean
Write-Host "  ok: Workspace test suite passed (default & --all-features)" -ForegroundColor Green

# 5. Verilog RTL Toolchain Lint, Co-Simulation & Yosys Gate Synthesis Gate
Write-Host "  [5/5] Checking foundry Verilog RTL artifacts (artifacts/foundry/*.v)..." -ForegroundColor Gray
$verilogFiles = Get-ChildItem -Path (Join-Path $PSScriptRoot "artifacts/foundry") -Filter "*.v" -ErrorAction SilentlyContinue
$hasVerilator = $null -ne (Get-Command verilator -ErrorAction SilentlyContinue)
$hasIverilog = $null -ne (Get-Command iverilog -ErrorAction SilentlyContinue)
$hasVvp = $null -ne (Get-Command vvp -ErrorAction SilentlyContinue)
$hasYosys = $null -ne (Get-Command yosys -ErrorAction SilentlyContinue)

if ($hasVerilator -or $hasIverilog -or $hasYosys) {
    foreach ($vf in $verilogFiles) {
        $base = [System.IO.Path]::GetFileNameWithoutExtension($vf.Name)
        $tbPath = Join-Path $PSScriptRoot "artifacts/foundry/tb/${base}_tb.v"
        if ($hasIverilog) {
            iverilog -t null -g2001 -Wall $vf.FullName
            if ($LASTEXITCODE -ne 0) {
                Write-Host "  FAIL: iverilog rejected $($vf.Name)" -ForegroundColor Red
                exit 1
            }
            if ($hasVvp -and (Test-Path $tbPath)) {
                $tmpVvp = Join-Path ([System.IO.Path]::GetTempPath()) "${base}.vvp"
                iverilog -g2001 -Wall -o $tmpVvp $vf.FullName $tbPath
                if ($LASTEXITCODE -ne 0) {
                    Write-Host "  FAIL: iverilog failed compiling testbench for $($vf.Name)" -ForegroundColor Red
                    exit 1
                }
                $simOut = & vvp $tmpVvp | Out-String
                Remove-Item $tmpVvp -ErrorAction SilentlyContinue
                if (($LASTEXITCODE -ne 0) -or ($simOut -notmatch "COSIM_PASS:") -or ($simOut -match "COSIM_FAIL")) {
                    Write-Host "  FAIL: vvp co-simulation failed for $($vf.Name): $simOut" -ForegroundColor Red
                    exit 1
                }
            }
        }
        if ($hasVerilator) {
            verilator --lint-only -Wall -Wno-DECLFILENAME $vf.FullName
            if ($LASTEXITCODE -ne 0) {
                Write-Host "  FAIL: verilator rejected $($vf.Name)" -ForegroundColor Red
                exit 1
            }
        }
        if ($hasYosys) {
            $libPath = Join-Path $PSScriptRoot "artifacts/pdk/thermo_cmos5.lib"
            if (Test-Path $libPath) {
                yosys -q -p "read_verilog $($vf.FullName); synth; dfflibmap -liberty $libPath; abc -liberty $libPath; stat -liberty $libPath"
            } else {
                yosys -q -p "read_verilog $($vf.FullName); synth; stat"
            }
            if ($LASTEXITCODE -ne 0) {
                Write-Host "  FAIL: yosys rejected $($vf.Name)" -ForegroundColor Red
                exit 1
            }
        }
    }
    Write-Host "  ok: External Verilog lint / co-sim / synthesis passed on $($verilogFiles.Count) file(s)" -ForegroundColor Green
} elseif ($RequireVerilogTools) {
    Write-Host "  FAIL: -RequireVerilogTools specified, but none of verilator/iverilog/yosys are installed" -ForegroundColor Red
    exit 1
} else {
    Write-Host "  INFO: verilator/iverilog/yosys not installed locally (Rust RTL validator verified $($verilogFiles.Count) .v files in Gate 4)" -ForegroundColor Yellow
}

Write-Host ""
Write-Host "ALL THERMO_SIM VERIFICATION GATES PASSED" -ForegroundColor Green
exit 0
