# Contributing

Bug reports and ideas are welcome in the issues. For a bug, say which system you use, what your monitors are and what you saw.

For code:

- Read [how it works](docs/how-it-works.md) and [the look](docs/look.md) first.
- No comments in code. Names carry the meaning and `docs` holds the explanations.
- Run `cargo fmt`, `cargo clippy --all-targets` and `cargo test`.
- `tests/on-linux.sh` runs the real app on a hidden desktop. `tests/on-windows.ps1` does the same on Windows and takes over the screen for a few minutes.
- `cargo run --release --example preview` draws the sky without running the app.
