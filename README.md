# Fragtake

Turn Counter-Strike 2 demos into highlights and cinematic footage on Windows.

**M0 - Technical validation.** We're testing demo parsing and recording. There's no installable build yet. Our first goal is to let you select a kill in a `.dem` file and export an MP4 with sound without typing console commands.

[Roadmap](docs/ROADMAP.md) - [Milestones](https://github.com/flxnsee/Fragtake/milestones) - [Issues](https://github.com/flxnsee/Fragtake/issues) - [Verification register](docs/verification.csv)

## First experiments

1. [Index four real demos](https://github.com/flxnsee/Fragtake/issues/1) and compare events against independent annotations.
2. [Record ten seconds of POV footage](https://github.com/flxnsee/Fragtake/issues/2) in a dedicated local demo session.
3. Connect both prototypes through a shared timeline and test the [D6 reference clip](docs/ROADMAP.md#d6).

## Contributing

Read the [contribution guide](CONTRIBUTING.md) before starting a task. It covers issues, branches, commits and pull requests.

If you find a vulnerability, [report it privately](SECURITY.md).

Fragtake is an independent project for local demo playback. Live matches are outside its scope.

[MIT License](LICENSE)

## Build the timing tests

From an x64 Visual Studio developer shell with CMake 3.25+ and Ninja, run these commands at the repository root.

```sh
cmake --preset release
cmake --build --preset release
ctest --preset release
```

See the [workspace map](docs/ROADMAP.md#approved-stack-and-repository-layout) for component boundaries.

## Inspect a local demo

The [Rust worker](workers/demo-parser/README.md) prints round starts and deaths as JSON. Run it on a trusted local fixture with `cargo run --locked --release -p fragtake-demo -- .local/sample.dem`.
