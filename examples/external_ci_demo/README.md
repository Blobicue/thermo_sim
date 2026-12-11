# External CI Starter Kit for `uses: Blobicue/thermo_sim@v3.4.0`

Drop these 3 files into any Verilog / FPGA / ASIC repository to run automated **1st & 2nd-order gate-level glitch VCD TVLA**, **Fault Injection verification**, and **GitHub Code Scanning SARIF v2.1.0 + HTML Compliance Certificates** on every pull request.

## Files
- `my_dom_core.v` — Minimal 2-share DOM-registered masked AND gadget.
- `my_dom_tb.v` — Fixed-vs-Random testbench emitting `sim.vcd` + `tvla_labels.txt`.
- `workflow_example.yml` — Copy to `.github/workflows/hardware-security.yml`.

## Local Quickstart
```bash
iverilog -g2001 -o sim.vvp my_dom_core.v my_dom_tb.v
vvp sim.vvp
thermo sec-audit --vcd sim.vcd --labels tvla_labels.txt --scope dut --order 1 \
  --period-ps 10000 --offset-ps 45000 --sarif sec_audit.sarif --html sec_audit.html --fips-gate
```
