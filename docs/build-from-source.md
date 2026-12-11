# Build CueFloat from source

**English** · [Español](build-from-source.es.md) · [Português (Brasil)](build-from-source.pt-BR.md)

These steps produce a local copy of CueFloat for an Apple Silicon Mac. You need Terminal, a graphical macOS session, and internet access for the first dependency download.

## Prepare your Mac

1. Run `uname -m` in Terminal. A native Apple Silicon session prints `arm64`.
2. Check that `xcrun --find clang` prints a path. If the developer tools are missing, run `xcode-select --install`, finish the installation, and check again.
3. Install stable Rust with Cargo by following the [official Rust instructions](https://www.rust-lang.org/tools/install). If you just installed it, open a new Terminal window. Check that `rustc -vV` shows `host: aarch64-apple-darwin` and that `cargo --version` responds.

## Get the code

Clone the repository, or check out a release tag:

```sh
git clone --branch v0.1.0 --depth 1 https://github.com/DevPicon/cuefloat.git
cd cuefloat
```

If you downloaded a source archive, unpack it and open Terminal in the folder that contains `Cargo.toml`, `Cargo.lock`, and `macos/`.

## Test, package, and open

Run these commands in order. Continue only when the previous one succeeds.

```sh
cargo test --locked
./macos/package.sh
file dist/CueFloat.app/Contents/MacOS/cuefloat
codesign --verify --strict dist/CueFloat.app
open dist/CueFloat.app
```

The tests end with `test result: ok`. The script builds in release mode with the versions pinned in `Cargo.lock`, adds the icon and legal notices, and applies an ad hoc signature for local use. Official releases are signed with Developer ID and notarized by Apple in a separate distribution step. `file` reports `Mach-O 64-bit executable arm64`. The signature check prints nothing when it succeeds. While developing, `cargo run --locked` starts the app straight from Terminal.

By default, opening CueFloat again focuses the instance that is already running. To try the package you just built, save any script you want to keep, quit the other instance, and open the package from the path above.

## Play your first script

1. Click the editor and type or paste a script long enough to overflow the window. Numbering the lines helps you follow the scroll.
2. Press **▶**. The text scrolls and later lines appear.
3. Press **⏸**. The same line stays in place. Press **▶** to continue or **■** to return to the beginning.
