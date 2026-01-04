# Halo Calculator

> The core calculator utility for [Halo OS](https://github.com/kaveen-lakmuthu/halo-os).

A lightweight, modular calculator built in pure Rust. It is designed to be portable, separating the mathematical engine from the GUI implementation, making it ready for future porting to the Halo OS kernel environment.

![Status](https://img.shields.io/badge/Status-Prototype-orange)
![Rust](https://img.shields.io/badge/Built_with-Rust-red)

## Screenshots

![Screenshot](screenshot.png)

## Features

* **Arithmetic Engine:** Powered by `fend-core` for accurate calculations.
* **Keyboard Support:** Full Numpad and Keyboard listener support (Enter to calculate, Backspace to delete).
* **Error Handling:** Prevents invalid inputs and handles errors gracefully.
* **Halo Architecture:** Strictly separates the "Message" logic from the "View" rendering.
* **Dark Mode:** Default dark theme using `iced`.

## Installation & Usage

This application is built for the Debian 13 environment as a testing ground for Halo OS software.

### Prerequisites
* Rust (latest stable)
* `build-essential` (for linking system libraries)

### Running the App
```bash
# Clone the repository
git clone https://github.com/kaveen-lakmuthu/halo-calc.git

# Enter directory
cd halo-calc

# Run in debug mode
cargo run --release

```

## Architecture

This project follows the **Halo Core** design philosophy:

1. **Core Logic:** The math evaluation is handled by the `fend-core` crate, ensuring logic is independent of the windowing system.
2. **Frontend:** The GUI is built with `Iced`.
3. **Event Loop:** Uses an `iced::Subscription` to bridge OS-level keyboard events to the application state.

## Roadmap

* [x] Basic Arithmetic (+ - * /)
* [x] Keyboard Input Support
* [ ] Scientific Mode (Sin, Cos, Tan)
* [ ] History Tape
* [ ] Port to Halo OS Native Syscalls

## License

MIT
