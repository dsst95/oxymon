# Contributing

Thanks for helping improve oxymon. Bug reports, documentation improvements,
hardware findings, and pull requests are welcome.

## Project overview

oxymon is Rust firmware for an STM32F429I-DISC1/STM32F429ZITx board with a
SparkFun MAX30105 breakout. The firmware uses Embassy, `embedded-hal`,
`no_std`, and Slint. This is an educational hobby project and is not intended
for medical or clinical use.

The main areas of the repository are:

- `src/main.rs`: application entry point and tasks.
- `src/drivers/`: board, display, and peripheral drivers.
- `src/slint_backend.rs`: Slint platform integration.
- `ui/`: Slint UI sources.
- `oxymon.ioc`: STM32CubeMX configuration.
- `oxymon_setup.resc`: Renode setup.
- `oxymon_platform.repl`: Renode platform description.
- `cad/`: enclosure CAD and print files.

## Development environment

### Requirements

- Git, to clone the repository and create a branch.
- Rust stable with the components and target declared in `rust-toolchain.toml`.
- A target supporting the Cortex-M4F firmware target
  `thumbv7em-none-eabihf`.
- Optional: probe-rs for flashing/running on hardware.
- Optional: Renode for emulator-based development.
- Optional: ST-Link utilities or an STM32-compatible debugger for board
  flashing.

The repository's Rust toolchain configuration installs the Rust source,
rustfmt, rust-analyzer, LLVM tools, and
`thumbv7em-none-eabihf` target. Install an additional useful component if it
is not already available:

```sh
rustup component add rustfmt clippy
```

Check the toolchain:

```sh
rustc --version
cargo --version
rustup target list --installed
cargo fmt --version
cargo clippy --version
```

For hardware debugging, the repository `.cargo/config.toml` uses probe-rs with
the `STM32F429ZITx` chip. Install probe-rs separately and make sure your
debug probe and board are supported.

For Renode-based emulator builds, Renode must be installed. The VS Code tasks
can build with `--features=emulator` and run `oxymon_setup.resc`.

### Clone and build

```sh
git clone https://github.com/dsst95/oxymon.git
cd oxymon
cargo build
```

The repository `.cargo/config.toml` sets
`thumbv7em-none-eabihf` as the default build target, so a normal `cargo build`
builds the firmware target. Cargo downloads dependencies on the first build;
build products are written below `target/`.

To build explicitly or for the emulator feature:

```sh
cargo build --target thumbv7em-none-eabihf
cargo build --target thumbv7em-none-eabihf --features=emulator
```

The emulator build is the configuration used with Renode. It changes
board-specific peripheral modules; do not treat an emulator-only build as
hardware validation.

## Before making a change

- For substantial changes or new features, open an issue to discuss the
  approach first.
- Keep changes focused and document hardware assumptions, pin assignments,
  wiring, and timing behavior that may affect users.
- Follow existing Rust and project style. Avoid dependencies unless they are
  needed.
- Keep UI changes in `ui/` and Rust-side integration in
  `src/slint_backend.rs` or `src/main.rs`, as appropriate.
- Preserve the project disclaimer and do not present oxymon as a medical
  device or clinical SpO2 measurement system.

Create a topic branch before editing:

```sh
git switch -c describe-your-change
```

## Checks and tests

Run the relevant checks from the repository root before opening a pull request:

```sh
cargo fmt --all -- --check
cargo build
cargo clippy --all-targets --all-features -- -D warnings
cargo test
RUSTDOCFLAGS='--deny warnings' cargo doc --all-features
```

Use `cargo fmt --all` to apply formatting. The project CI also runs dependency
policy and vulnerability checks:

```sh
cargo install cargo-deny cargo-audit
cargo deny check
cargo audit
```

Firmware, target, or host test support may differ depending on the area being
changed. State exactly what you ran and what could not be run.

For hardware changes, describe the board, probe or debugger, sensor/breakout,
wiring/pin configuration, firmware configuration, and test performed. For
Renode changes, include the emulator version and setup used.

## Pull requests

- Explain the problem and the change, and link any related issue.
- Include or update tests for behavior changes where practical.
- Update documentation and examples for public or setup behavior changes.
- Report commands run and their results; call out checks that could not run.
- State relevant hardware, wiring, board, sensor, or measurement assumptions,
  and whether hardware or emulator validation was performed.
- Keep unrelated formatting or refactoring out of the change.

The pull request template includes a checklist to help summarize validation and documentation updates.

Please follow the [Code of Conduct](CODE_OF_CONDUCT.md) in all project spaces.
