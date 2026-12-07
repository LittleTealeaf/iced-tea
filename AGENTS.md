# Agent Guidelines for Rust Code Quality

This document provides guidelines for maintaining high-quality Rust code in `iced-tea`. These rules MUST be followed by all AI coding agents and contributors.

## Core Principles

- Maximize clarity, type safety, and code reuse (DRY) while keeping abstractions minimal and zero-cost where possible.
- Follow strict Rust and Clippy lints defined in `Cargo.toml` (`pedantic`, `complexity`, `nursery`, `std_instead_of_core`, `str_to_string`, `indexing_slicing`, `missing_debug_implementations`, `allow_attributes_without_reason`).
- Minimize monomorphization bloat and compiled binary code size across `Signal` / `Model` / `Component` / `App` combinators without regressing ergonomics or runtime performance.

### Examples & Binary Size Tracking

- `examples/` contains four runnable Iced examples of varying complexity that collectively exercise every `iced-tea` feature and are tracked in CI via `cargo-binary-size` (`cargo build --release --examples --all-features`):
  - `counter`: minimal `App` baseline — `boot`, `config`, `view`, `update`, `Signal::Done`, `Signal::done()`, `Signal::ok()`.
  - `async_fetcher`: intermediate async & combinator showcase — `boot` with startup `Task`, `Signal::perform`, `Signal::future`, `Signal::delayed`, `Signal::from(Task)`, `Signal::batch`, `Signal::sequence`, `Signal::chain`, `Signal::merge`, `Signal::on_error`, `Signal::ignore_error`, `Signal::maybe_on_error`, and custom `App::on_error`.
  - `nested_components`: intermediate-advanced hierarchy showcase — `Model`, `Component`, borrowed `Context<'a>`, outbound event translation via `Model::map_update`, void child lifting via `Model::empty_update`, `Component::render_into` / `view_into`, and custom `HandleMessage<T>` dispatch.
  - `task_dashboard`: full-featured multi-component application — multiple `Component`s (`TaskEditor`, `TaskList`, `NotificationBanner`) sharing a borrowed `DashboardContext<'a>`, `From<ChildMsg> for ParentMsg`, `map_update`, `empty_update`, `HandleMessage`, async combinators, error recovery, and `App::config` title/theme configuration.
- Whenever a new public trait method, `Signal` combinator, or Cargo feature is added to `iced-tea`, update the most fitting example(s) and verify headless unit tests within the examples pass.
- Before finishing changes, verify that all targets and examples pass formatting, Clippy, tests, doctests, doc builds, and release example compilation (`cargo build --release --examples --all-features`).

## Struct, Enum, and Trait Design

- Keep types focused on a single responsibility.
- Derive common traits (`Debug`, `Clone`, `PartialEq`, `Eq`, `Default`) where appropriate.
- Prefer composition with `Model` and `Component` over monolithic application state.
- Ensure all public items have clear doc comments.

## Testing

- Write unit and integration tests for new functions, combinators, and trait behaviors.
- Include headless `#[cfg(test)]` tests in examples verifying update/model transitions without requiring a display server.
- Do not commit commented-out tests, `dbg!`, or stray `println!` statements.

## Version Control & Tools

- Use `cargo fmt --check` for formatting (`rustfmt.toml` enforces `edition = "2024"`, `max_width = 110`, Unix newlines).
- Use `cargo clippy --all-targets --all-features -- -D warnings` (never `#![deny(warnings)]` in source).
- Use Conventional Commits for PR titles and commit messages (`feat:`, `fix:`, `docs:`, `ci:`, `chore:`, etc.).

## Before Committing

- [ ] `cargo fmt --check` passes
- [ ] `cargo clippy --all-targets --all-features -- -D warnings` passes
- [ ] `cargo check --no-default-features` and `cargo test --lib --no-default-features` pass
- [ ] `cargo test --workspace --all-targets --all-features` and `cargo test --workspace --doc --all-features` pass
- [ ] `RUSTDOCFLAGS="-D warnings" cargo doc --workspace --all-features --no-deps` passes
- [ ] `cargo build --release --examples --all-features` succeeds
