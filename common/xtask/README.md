# cargo-xtask

This crate implements the `cargo xtask` pattern to automate solution initialisation and routing synchronisation for the `advent-of-code` workspace.

## Configuration

The command alias is configured in `.cargo/config.toml`:
```toml
[alias]
xtask = "run --package xtask --"
```

## Commands

### 1. Synchronise Solutions (Sync Mode)
To scan the workspace for existing solutions, regenerate the dependency lists in `common/router/Cargo.toml`, and rebuild the match-arm routing table in `common/router/src/lib.rs`:

```bash
cargo xtask
```

* **Note**: It dynamically detects if solution crates implement `part_2` (e.g. Day 25 solutions which typically only have `part_1`) and only generates match arms for parts that exist.

### 2. Initialise a New Solution (Init Mode)
To initialise a new solution crate for a specific year and day:

```bash
cargo xtask <YEAR> <DAY>
```

Example:
```bash
cargo xtask 2025 1
```

This command will:
1. Create a new directory structure under `<YEAR>/<DAY>/src`.
2. Generate the package's `Cargo.toml`.
3. Generate the solution entry points inside `<YEAR>/<DAY>/src/lib.rs` using an embedded solution template.
4. Automatically register `"<YEAR>/*"` in the workspace root `Cargo.toml`'s members list if not already present.
5. Automatically trigger **Sync Mode** to compile and route the new day.

> **Tip: Handling Single-Part Puzzles (e.g. Day 25)**
>
> Since all initialised day crates are created with a template containing a `pub fn part_2` by default, if a puzzle only has a single part:
> 1. Delete (or comment out/rename) the `pub fn part_2` block inside your solution's `lib.rs` (e.g. `2024/25/src/lib.rs`).
> 2. Run `cargo xtask` (Sync Mode).
>
> The generator will automatically detect that `pub fn part_2` is missing and remove the corresponding match arm from the router!
