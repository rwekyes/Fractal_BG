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

## Status (last updated 2026-12-20)

Feature 1 ("Print the Mandelbrot to a file") is done and merged into `main`.

Working on **feature 2, "Editable color palette"**, on branch
`feature/color-palette`. The plan, one commit per step:

1. ✅ `Rgb` with `lerp`
2. ✅ `Palette` (private `stops`, `new` returns `Result<_, PaletteError>`),
   `color_at(t)`
3. ✅ `Palette::color_for(escape, max_iter)` and the `INSIDE` const
4. ✅ `render` takes `&Palette` and returns RGB bytes; `main` uses a
   hard-coded 5-stop palette (`.expect`) and saves with `ColorType::Rgb8`.
   `shade` is removed. There are 23 tests and all pass, and clippy and fmt
   are clean.
5. **Next: palette file.** `FromStr` for `Rgb` (hex like `#206bcb`), parse a
   text file with one color per line, and load a default file at startup.
   If the default file is missing, fall back to the built-in palette. A
   file that exists but doesn't parse is an error. `PaletteError` grows
   variants and gets `Display` and `std::error::Error`; `main` switches to
   `Result<(), Box<dyn Error>>` so `?` works for palette and image errors.
6. Command-line flags that override the file (parse `std::env::args` by
   hand).
7. A `--palette-file <path>` flag for a custom file.

The user chose this order: the file is the default, flags override it.

Small cleanups to suggest at the start of step 5: `render`'s doc comment
has a stray comma ("three bytes per pixel, (red,"), `mandelbrot.rs` tests
are missing a blank line after `fn white()`, and the `.expect` message is
capitalized (convention is lowercase). These go in their own commit.

Later ideas:
- Color spacing: the linear `color_for` mapping puts most of the image on
  the first stop (mostly navy). Revisit with cycling or smooth coloring
  once the basic features are in; only `color_for` changes.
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
  - `render(image_size, center, view_width, max_iter, &Palette) -> Vec<u8>`:
    RGB buffer, 3 bytes per pixel, row-major, built by appending
- `src/palette.rs`:
  - `Rgb { r, g, b }` (`Copy`, `Eq`), `const fn new`, `lerp(self, other, t)`
  - `Palette`: evenly spaced stops; `new(Vec<Rgb>) -> Result<Palette,
    PaletteError>` refuses an empty list; `color_at(t)` clamps `t` to 0..1;
    `color_for(Option<u32>, max_iter)` maps escape time linearly
  - `INSIDE`: the color for points in the set (black)
- `src/main.rs`: binary entry point. Renders the default view with a
  hard-coded palette and saves `mandelbrot.png`; returns
  `image::ImageResult<()>`
- Unit tests live in a `#[cfg(test)] mod tests` at the bottom of each module.

## Commands

```
cargo build
cargo test
cargo clippy
cargo fmt
cargo run --release   # use release mode for renders; debug builds are slow
```
