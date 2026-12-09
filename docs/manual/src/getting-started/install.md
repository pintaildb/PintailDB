# Install

## Python

```bash
pip install pintaildb
```

Then `import pintail`. Wheels are published for Linux, macOS and Windows, for every CPython from 3.9 on.
pyarrow, pandas and Polars are optional; install the ones you use.

## The shell and the C library

Each [release](https://github.com/pintaildb/pintaildb/releases) has archives for Linux (x86_64) and macOS
(Apple silicon) with the `pintail` shell in `bin/` and the C library (shared and static) in `lib/`:

```bash
tar xzf pintail-v1.0.0-aarch64-apple-darwin.tar.gz
./pintail-v1.0.0-aarch64-apple-darwin/bin/pintail
```

## From source

You need Rust 1.95 or later; the repository's `rust-toolchain.toml` selects it if you use `rustup`.

```bash
git clone https://github.com/pintaildb/pintaildb.git
cd pintaildb
cargo build --release -p pintail-cli       # the shell: target/release/pintail
cargo build --release -p pintail-capi      # the C library: target/release/libpintail_capi.*
cargo build --release -p pintail-server    # the server: target/release/pintail-server
```

A release build takes several minutes, and some gigabytes of disk for `target/`.

## Rust

The crates are not on crates.io yet. Add the `pintail` crate from git:

```toml
[dependencies]
pintail = { git = "https://github.com/pintaildb/pintaildb" }
```

## Server with Docker

The repository's `Dockerfile` builds an image of `pintail-server`:

```bash
docker build -t pintail-server .
```

## Check that it works

```bash
pintail -c "SELECT 42 AS answer"
```
