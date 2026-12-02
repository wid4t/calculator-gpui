# Calculator GPUI

Simple desktop calculator built with Rust and [GPUI](https://github.com/zed-industries/zed/tree/main/crates/gpui).

## Features

- Basic arithmetic: `+`, `−`, `×`, `÷`
- Decimal numbers
- Clear button
- Equals button
- Dark UI

## Requirements

- Rust toolchain
- Platform dependencies required by GPUI

Install Rust from [rustup.rs](https://rustup.rs/).

## Run

```bash
cargo run
```

## Controls

Click calculator buttons to enter numbers and operations.

`C` clears calculator state.

`=` calculates result.

Division by zero returns `0`.

## Project layout

```text
.
├── Cargo.toml
├── README.md
└── src
    └── main.rs
```

## License

MIT
