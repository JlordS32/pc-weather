# PC Weather

Your desktop gets weather based on how your PC is doing. It rains when memory fills up, storms when the processor is maxed out and snows when you walk away.

## Run it

You need Windows 10 or 11 and [Rust](https://rustup.rs).

```
cargo run --release
```

A small weather icon appears by the clock, sometimes behind the `^` arrow. Hover over it for the current reading. Click it to:

- pick a weather yourself, or go back to **Follow my PC**
- **Pause**
- **Quit**

A healthy PC gets 20 seconds of sun and then a clear screen. To see the rest straight away, pick one from the menu or run `pc-weather --weather storm` (or `sun`, `rain`, `snow`).

[How it works](docs/how-it-works.md)
