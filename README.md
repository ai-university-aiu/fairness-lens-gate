<h1 align="center">Fairness Lens Gate</h1>

<p align="center">Founder: D. R. Dison (https://www.linkedin.com/in/d-r-dison)</p>

<p align="center">
  <img src="https://img.shields.io/badge/license-Apache--2.0-blue?style=for-the-badge" alt="license Apache--2.0">
  <img src="https://img.shields.io/badge/language-Rust-orange?style=for-the-badge" alt="language Rust">
  <img src="https://img.shields.io/badge/version-0.1.0-blue?style=for-the-badge" alt="version 0.1.0">
</p>

<p align="center"><strong>Fails when a required fairness measure or group is missing from your numbers, over its limit, or when two measures disagree.</strong></p>

---

> **Passing this gate is not proof that a model is fair.** It checks that the numbers your policy requires were supplied and are within its limits. It does not check how they were computed.

## What it is

Fairness metrics can contradict each other. Demographic parity (equal rates of positive decisions) can pass while equality of opportunity (equal acceptance of qualified people) fails. A team that computes only the first stops at a clean result.

`fairness_lens_gate` reads numbers **another program computed** and checks them against a written policy. It computes no metrics and repairs no bias.

| Finding | Meaning |
|---|---|
| missing slice | a group the policy requires was not supplied |
| undersized slice | a group has fewer members than the policy's minimum |
| missing value | a required metric has no number for a group |
| exceeded gap | highest minus lowest value is over the limit |
| lens conflict | one required metric passes while another fails on the same groups |

A *lens* is one required metric. A *slice* is the test data of one group.

## Use

```
cargo build --release
target/release/fairness_lens_gate check   --metrics slice_metrics.json --policy fairness_policy.json
target/release/fairness_lens_gate explain --metrics slice_metrics.json --policy fairness_policy.json
```

Add `--output <location>` to write the report to a file instead of the screen.

Exit codes: `0` passed, `1` finding, `2` configuration or schema error, `3` unreadable input or location, `4` internal error.

### Policy

```json
{"schema_version": 1, "model_classes": {"credit_decision": {
  "minimum_slice_size": 30,
  "slice_groups": [{"name": "group", "slices": ["group_a", "group_b"]}],
  "required_metrics": [
    {"metric": "selection_rate", "maximum_gap": 0.05},
    {"metric": "true_positive_rate", "maximum_gap": 0.05}]}}}
```

### Metrics (made-up numbers)

```json
{"schema_version": 1, "model_class": "credit_decision",
 "slices": [{"slice": "group_a", "size": 500}, {"slice": "group_b", "size": 400}],
 "values": [
  {"slice": "group_a", "metric": "selection_rate", "value": 0.41},
  {"slice": "group_b", "metric": "selection_rate", "value": 0.42},
  {"slice": "group_a", "metric": "true_positive_rate", "value": 0.80},
  {"slice": "group_b", "metric": "true_positive_rate", "value": 0.60}]}
```

`explain` then prints:

```
The gate failed for model class credit_decision.
Lens selection_rate on slice group group: passed, gap 0.01 against a maximum of 0.05, lowest group_a, highest group_b.
Lens true_positive_rate on slice group group: failed, gap 0.2 against a maximum of 0.05, lowest group_b, highest group_a.
Lens conflict on slice group group: selection_rate passed while true_positive_rate failed.
Passing this gate is not proof that a model is fair. It only checks that the required numbers were supplied and are within the limits the policy names; it does not check how they were computed.
```

The file formats are published in [`schemas/`](schemas/). Numbers are compared as exact decimals (up to 18 places).

## Cloud storage (optional)

`cargo build --release --features cloud_storage` accepts `gs://bucket/object`, `s3://bucket/object` and `abfss://container@account.dfs.core.windows.net/object`. Each platform uses its standard credential settings. The default build is local files only.

| Location | Status |
|---|---|
| local files | tested |
| `s3://` | tested against the moto emulator; real cloud untested |
| `abfss://` | short form tested against the Azurite blob emulator; long form and real cloud untested |
| `gs://` | reading tested against fake-gcs-server; writing tested only against an in-memory stand-in; real cloud untested |

## Status

Version 0.1.0. On one Linux machine: 28 tests pass in the default build and 33 with all features; clippy reports no warnings. macOS and Windows are untested.

To run the emulator tests, start moto on port 5001, fake-gcs-server on 4443 and Azurite on 10000, create the Azurite container `fairness-lens-gate-test`, then `EMULATOR_TESTS=1 cargo test --all-features`.

## Related work

[fairgov](https://github.com/Super-AI-Safety/fairgov), [fairpipe](https://pypi.org/project/fairpipe/), Fairlearn, Aequitas and AI Fairness 360 **compute** fairness metrics, and fairgov and fairpipe can also gate what they compute. Use them for that. This tool only checks the completeness and limits of numbers you already have. The full prior-art record is in [`docs/1_Definition_v1.txt`](docs/1_Definition_v1.txt).

## Documents

Design documents are in [`docs/`](docs/), the paper in [`paper/`](paper/), and the family rules in [`CONSTITUTION.md`](CONSTITUTION.md).

## License

Apache-2.0.
