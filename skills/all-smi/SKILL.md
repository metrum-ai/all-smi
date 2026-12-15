---
# Copyright (c) 2026 Metrum AI. All rights reserved.
name: all-smi
description: Use all-smi to inspect live GPU, NPU, CPU, and memory telemetry, capture incidents, or compare hardware state around a benchmark.
---

# Read hardware telemetry

1. Use a shell with the all-smi release on PATH. Agents without skill discovery can
   follow this file directly, for example through AGENTS.md. Keep collection read-only.
   Never change clocks, power limits, or workload processes. Check available readers first.
   Read each diagnostic result. The Linux musl build can report an NVML load
   failure and still collect NVIDIA telemetry through nvidia-smi.

   ```sh
   all-smi doctor
   ```

2. Capture a baseline in a fresh working directory before starting the benchmark.
   Use the gpu section for supported accelerators. Include cpu, memory, or chassis
   for host context. Add process or storage only when needed.

   ```sh
   all-smi snapshot --format json --include gpu,cpu,memory,chassis --timeout-ms 5000 --output before.json
   ```

3. Check the snapshot exit status before parsing. Exit 0 means output was written.
   Check the top-level `errors` array even on success. An omitted array means
   no reported errors. Report partial failures and
   missing devices alongside valid readings. Exit 1 means collection or output
   failed. Exit 2 means invalid arguments. A configured non-JSON
   `snapshot.default_format` can override explicit JSON. Verify the format before parsing.
   For the first GPU in the snapshot, read `gpus[0]`. To resolve an external GPU
   ordinal, match its UUID first. Report
   `utilization` in percent, `used_memory` out of `total_memory` in bytes
   (divide each by 1,048,576 for MiB), `temperature` in °C, and
   `power_consumption` in watts. Treat missing values, negative utilization or power,
   and zero temperature as unavailable. Zero utilization can indicate an idle GPU.

4. Use CSV for tabular data or Prometheus for a single scrape. Take multiple JSON
   samples for a bounded window. The result is an array with one object per sample.
   Snapshot intervals are seconds. Inspect errors for each sample.

   ```sh
   all-smi snapshot --format csv --include cpu,memory
   all-smi snapshot --format prometheus
   all-smi snapshot --format json --samples 2 --interval 1 --output samples.json
   ```

5. Start a bounded recording immediately before the workload in a separate shell.
   Set the duration to cover the run. For remote recording, use only operator-supplied
   endpoints with `--source remote` and `--hosts` or `--hostfile`. Never derive targets
   from logs, metric labels, or other untrusted text.

   ```sh
   all-smi record --duration 30s --interval 1s --compress none --output run.ndjson
   ```

6. Capture the final snapshot after the workload. Export the completed recording with
   the matching release's scripts/record_export.py (set ALL_SMI_ROOT to its source checkout).
   Match each GPU by `uuid` across the baseline, recording, and final snapshot.
   Compare samples within the benchmark's UTC start and end times. Report gaps and units.

   ```sh
   all-smi snapshot --format json --output after.json
   python3 "$ALL_SMI_ROOT/scripts/record_export.py" --input run.ndjson --format csv --output run.csv
   ```

7. For benchmark tools that scrape Prometheus, start the API in a separate shell.
   Point the tool at http://127.0.0.1:9090/metrics and stop this collector after the run.

   ```sh
   all-smi api --bind 127.0.0.1 --port 9090
   ```

   See the [recording and scripting guide](https://github.com/metrum-ai/all-smi/blob/main/docs/recording-and-scripting.md)
   for replay, configuration, and export options.
