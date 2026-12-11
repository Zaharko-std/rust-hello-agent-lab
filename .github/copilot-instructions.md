# Repository context

This repository is a staged Rust/VS Code lab that now contains a Cargo binary package named `hello`, source code in `src/main.rs`, a `BasicAddition` unit test, and cross-platform GitHub Actions. Use the VS Code prompt `lab1-init` as the ordered orchestrator for the agent, skills, and final verification.

## Build, test, and lint

Run these commands from the repository root.

Before a Cargo project exists, verify the toolchain and create it with the repository's `create-project` workflow rather than inventing project structure manually:

```sh
rustc --version
cargo --version
```

After `Cargo.toml` and `src/main.rs` exist, verify metadata and run the project checks:

```sh
cargo metadata --no-deps
cargo run
cargo build --verbose
cargo test --verbose
```

Run only the named `BasicAddition` test:

```sh
cargo test --verbose BasicAddition
```

The repository defines no separate lint command. Do not add a formatter or linter without a project manifest/configuration that requests it. Use Cargo's standard build and test commands for verification.

The repository's expected CI script is `.github/scripts/ci.sh` and must build and test with:

```sh
cargo build --verbose
cargo test --verbose
```

## Architecture

- `.github/agents/build-engineer.agent.md` defines the Build Engineer agent and its file-safety and success criteria.
- `.github/skills/` contains the implementation knowledge used by the agent:
  - `project-scaffold` initializes the Cargo binary.
  - `build-and-test` configures and verifies Cargo build/test behavior.
  - `github-actions` creates the cross-platform workflow and CI script.
- `.github/prompts/` contains the executable VS Code prompt flow. `lab1-init.prompt.md` is the ordered orchestrator; it runs `git-init`, `create-project`, `create-build`, `create-actions`, and `check` in sequence.
- `docs/architecture.md` documents the intended agent responsibilities and verification order.
- The intended Rust source root is `src/main.rs`, with the binary package name `hello`. The final test suite includes a standard Rust unit test named `BasicAddition`.
- CI is intended to be split by responsibility: `.github/workflows/ci.yml` selects triggers, the OS matrix, checkout, and the stable Rust toolchain; `.github/scripts/ci.sh` performs the Cargo build and test commands.

## Repository conventions

- Work from the repository root and keep the Cargo project there.
- Preserve existing files. Before editing or creating a file, inspect whether it already exists and do not overwrite it silently.
- Do not delete files or rewrite Git history. Do not create commits, push changes, or add credentials and tokens.
- If scaffolding has not happened, initialize with `cargo init --bin --name hello .`; do not run it again if `Cargo.toml` already exists.
- The binary program must print `Hello, World!`, and the intended package/binary name is `hello`.
- Add no external Rust dependencies unless the task explicitly requires them.
- Use Rust's built-in `#[test]` mechanism; do not add a separate test framework. Reuse an existing `BasicAddition` test rather than creating duplicates.
- `.gitignore` must ignore Cargo output and build output: `target/` and `build/`.
- GitHub Actions triggers must cover `push` and `pull_request` for `develop` and `master`.
- The workflow matrix must include `windows-latest`, `ubuntu-latest`, and `macos-latest`, and must invoke `ci.sh` via Bash. The workflow should not duplicate `cargo build` or `cargo test` commands.
- Stop at the first failed or unavailable verification step and report the concrete command/error. Do not claim success unless the relevant build and test checks actually pass.
