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
- Run `cargo fmt` *before* `git add`. Formatting-only changes to code that is
  already committed go in their own commit.
- Check `git status` and `git diff --staged` before every commit.
- `git commit --amend` is fine for a commit that hasn't been pushed yet, and
  only then.
- Merge finished branches into `main` locally with `git merge --no-ff`, push,
  then delete the branch. To pick up changes from `main`, merge `main` into
  the feature branch. Don't rebase branches that are already pushed.

## Status (last updated 2026-12-19)

Working on **feature 1, "Print the Mandelbrot to a file"**, on branch
`feature/mandelbrot-file` (pushed, in sync with origin).

Done: `Complex`, `escape_time`, `pixel_to_point`, `shade`, `render`. There
are 17 tests and all pass, and clippy and fmt are clean.

**Next: step 3, writing a PNG.** It's already explained to the user but not
started. It's two commits:
1. `cargo add image --no-default-features --features png`, then commit
   `Cargo.toml` and `Cargo.lock` ("Add image crate for PNG output").
2. Replace `main.rs`. It returns `image::ImageResult<()>`, renders
   1920×1080 at center (-0.75, 0), view width 4.2, max_iter 200, and writes
   `mandelbrot.png` with `image::save_buffer(..., image::ColorType::L8)?`.
   Add `/mandelbrot.png` to `.gitignore` in the same commit ("Write rendered
   Mandelbrot to mandelbrot.png").

After that, feature 1 is done. Merge `feature/mandelbrot-file` into `main`
with `--no-ff`, push, then delete the branch locally and on origin.

Later ideas:
- A pre-commit hook running `cargo fmt --check`.
- A `View` struct to replace the separate `center` and `view_width`
  arguments (needed for feature 3).

## Layout

- `src/lib.rs`: library root, declares the modules
- `src/complex.rs`: `Complex` (f64 re/im) with `Add`, `Mul`, `norm_sqr`
- `src/mandelbrot.rs`:
  - `escape_time(c, max_iter) -> Option<u32>`
  - `pixel_to_point(pixel, image_size, center, view_width) -> Complex`: the
    view is a center point plus a width in the complex plane, and the y axis
    is flipped so the imaginary axis points up
  - `shade(escape, max_iter) -> u8`: gray level. The set is black, fast
    escapes are white. This is the piece the palette (feature 2) replaces.
  - `render(image_size, center, view_width, max_iter) -> Vec<u8>`: grayscale
    buffer, row-major (`py * width + px`)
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
