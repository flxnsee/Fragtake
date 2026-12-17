# Demo event index

Run from the repository root with stable Rust. Use trusted local fixtures during M0. The worker runs as a separate process but has no sandbox or enforced memory limit yet.

```powershell
cargo run --locked --release -p fragtake-demo -- .local/sample.dem
cargo test --locked
```

The CLI reads one file and writes JSON to stdout after parsing. Errors go to stderr with a nonzero exit status. The round_starts array contains source ticks. Each entry in deaths carries a tick, attacker, victim and headshot flag. IDs are raw event values and can include zero. Missing or unrecognized values become null. Do not treat these as Steam IDs or use event counts as final match statistics.

## Local regression check

Use the [demoparser fixture](https://github.com/LaihoE/demoparser/blob/2e83bd2b0308d7e04e45067b476441b2026ad3c4/src/parser/test_demo.dem) at the pinned revision. Save it as .local/sample.dem and verify the SHA-256 before running the test.

```powershell
$env:FRAGTAKE_SAMPLE = (Resolve-Path .local/sample.dem).Path
if ((Get-FileHash $env:FRAGTAKE_SAMPLE).Hash -ne '84a1a4191302bdd2a3bbb5a727842093744b1fb1a228aeec630369e44b622cb2') {
    throw 'Unexpected sample'
}
cargo test --locked --release -- --include-ignored
```

The first Windows run on this 60,601,900-byte demo yielded 10 round starts and 73 deaths. The first death was at tick 3086. Five warm runs gave identical JSON and the input checksum stayed unchanged. These observations catch regressions in this parser. Independent annotation, D1-D4 coverage, positions, inventory, inputs, voice availability and cold-run benchmarks remain open in [issue #1](https://github.com/flxnsee/Fragtake/issues/1).
