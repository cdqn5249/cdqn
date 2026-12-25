# Task Log: 2026-12-25_laptop-hardware-baseline

- **Task ID:** 2026-12-25_laptop-hardware-baseline
- **Date:** 2026-12-25
- **Scope:** laptop-hw-baseline
- **Goal:** Capture a redacted local laptop hardware baseline (profile + receipt) and record a non-PII summary.

## Redacted Hardware Summary (non-PII)
- **OS:** Microsoft Windows 11 Home 10.0.26300 (64-bit), AC online, battery ~96% (not charging)
- **CPU:** Intel Core i7-8565U (4 cores / 8 logical), max/current 2001 MHz, L2 1024 KB, L3 8192 KB, x86_64
- **RAM:** 16 GB total (2x8 GB modules reported), configured 2400 MHz, SMBIOS type 26
- **GPU:** NVIDIA GeForce GTX 1050 Ti with Max-Q Design (4096 MiB, driver 31.0.15.3742) + Intel UHD Graphics 620 (1024 MiB, driver 31.0.101.2140); nvidia-smi present (query used, no UUID/serial)
- **NPU/AI accelerator:** NOT_DETECTED (no matching NPU/Neural/AI Boost/VPU/ComputeAccelerator device)
- **Storage:** NVMe SSD, ~954 GB (model string redacted; no serial)
- **NICs:** Intel Wireless-AC 9560 (802.11, 780 Mbps, Up); Hyper-V Virtual Ethernet Adapter (802.3, 10 Gbps, Up) (no MAC/IP recorded)

## Benchmarks (local, lightweight; 1 warmup discarded + N=5 measured; outcome Val uniform across 5 runs)
- **CPU integer kernel proxy (10,000,000 add/xor/shift ops/run, alg context sha3-256):** min 2718.034 ms, max 2840.568 ms, p50 2730.156 ms, p99 2840.568 ms, variance 2849.60091 ms^2
- **RAM buffer copy proxy (16 MiB):** min 4.055 ms, max 4.375 ms, p50 4.087 ms, p99 4.375 ms, variance 0.013943 ms^2 (~3914.85 MB/s p50)
- **Storage write+flush (16 MiB, temp file deleted immediately):** min 17.317 ms, max 41.317 ms, p50 18.165 ms, p99 41.317 ms (~880.81 MB/s p50)
- **Storage read (16 MiB):** min 14.687 ms, max 18.309 ms, p50 15.861 ms, p99 18.309 ms (~1008.76 MB/s p50)
- **Unavailable counters:** energy_J=NOT_AVAILABLE, pmu_misses=NOT_AVAILABLE, die_temp_C=NOT_AVAILABLE

## Local-Only Files Created (NOT pushed)
- `profiles/laptop_baseline.qnl.profile` (local-only, UTF-8, `QNL:PRF:1`, sig local-unsigned)
- `receipts/laptop_baseline.qnl.receipt` (local-only, UTF-8, `QNL:RCP:1`, 3 hash-chained sha3-256 records, sig local-unsigned)
- Temp benchmark file `profiles/_bench_tmp.bin` was deleted immediately after measurement (confirmed absent).

## Files Changed (pushed)
- Updated `.gitignore` (added `profiles/*.qnl.*`, `receipts/*.qnl.*`)
- Created `logs/2026-12-25_laptop-hardware-baseline.md`
- Updated `logs/index.md`

## Push Method
- GitHub MCP server (`push_files`) to `cdqn5249/cdqn` branch `main`.
- Pushed files (only): `.gitignore`, `logs/index.md`, `logs/2026-12-25_laptop-hardware-baseline.md`.
- Confirmed `profiles/` and `receipts/` NOT included in push.

## Status
- **Status:** DONE
- **Commit:** 01fdf6f87493996db06b0a04007a21aae71b2db4
