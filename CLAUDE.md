# Fractal_BG

A Rust program that renders Mandelbrot fractals as wallpapers. The roadmap is
in `design/Feature_List.txt`, and we work through it in order.

## This is a learning project: the user types the code

The user is learning Rust and good git habits. They know the fractal math
already (Mandelbrot, escape time, perturbation) from an earlier Java project,
so explanations should be about **Rust and git**, not the math.

- **Do not write or edit source files** (`src/`, `Cargo.toml`, tests). The user
  types all of it so it sticks.
- Work in **small steps**. For each step:
  1. Say what comes next and why it's the next piece.
  2. Show the code as a snippet and explain the Rust ideas in it (ownership,
     traits, `Option`/`Result`, borrowing, and so on) as they come up.
  3. Wait while the user types it.
  4. Review: read the files and run `cargo build`, `cargo test`,
     `cargo clippy`, `cargo fmt --check`. Give specific feedback.
  5. Guide the commit (see below), then move on.
- Read-only commands (build, test, clippy, git status/log/diff) are fine to
  run. Leave commits, merges, and pushes to the user, and tell them the commands.
- Prefer writing small things ourselves over pulling in crates when the point
  is learning (e.g. our own `Complex` instead of `num-complex`). Bring in a
  crate when hand-rolling it teaches nothing (e.g. PNG encoding).

## Git workflow

- `main` stays clean. Each feature gets a branch: `feature/<name>`. Setup and
  tooling go on `chore/<name>`.
- Commit one logical change at a time, and keep the code building with tests
  passing at every commit.
- Commit messages: a short imperative subject ("Add escape_time for Mandelbrot
  iteration"), a blank line, then a body explaining *why* when that isn't obvious.
  Wrap the body at about 72 columns.
- Formatting-only changes (`cargo fmt`) go in their own commit.
- Check `git status` and `git diff --staged` before every commit.
- Merge finished branches into `main` locally with `git merge --no-ff`, push,
  then delete the branch. To pick up changes from `main`, merge `main` into
  the feature branch. Don't rebase branches that are already pushed.

## Layout

- `src/lib.rs`: library root, declares the modules
- `src/complex.rs`: `Complex` (f64 re/im) with `Add`, `Mul`, `norm_sqr`
- `src/mandelbrot.rs`: `escape_time(c, max_iter) -> Option<u32>`
- `src/main.rs`: binary entry point (still a placeholder)
- Unit tests live in a `#[cfg(test)] mod tests` at the bottom of each module.

## Commands

```
cargo build
cargo test
cargo clippy
cargo fmt
cargo run --release   # use release mode for renders; debug builds are slow
```
