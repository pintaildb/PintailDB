# Install

## Python

```bash
pip install pintaildb
```

Then `import pintaildb`. Wheels are published for Linux, macOS and Windows, for every CPython from 3.9 on.
pyarrow, pandas and Polars are optional; install the ones you use.

## The shell and the C library

Each [release](https://github.com/pintaildb/pintaildb/releases) has archives for Linux (x86_64 and
aarch64), macOS (Apple silicon and Intel) and Windows (x64), with the `pintaildb` shell in `bin/` and the C library
(shared and static) in `lib/`:

```bash
tar xzf pintaildb-v0.1.1-aarch64-apple-darwin.tar.gz
./pintaildb-v0.1.1-aarch64-apple-darwin/bin/pintaildb
```

## From source

You need Rust 1.95 or later; the repository's `rust-toolchain.toml` selects it if you use `rustup`.

```bash
git clone https://github.com/pintaildb/pintaildb.git
cd pintaildb
cargo build --release -p pintaildb-cli       # the shell: target/release/pintaildb
cargo build --release -p pintaildb-capi      # the C library: target/release/libpintaildb_capi.*
cargo build --release -p pintaildb-server    # the server: target/release/pintaildb-server
```

A release build takes several minutes, and some gigabytes of disk for `target/`.

## Rust

The crates are not on crates.io yet. Add the `pintaildb` crate from git:

```toml
[dependencies]
pintaildb = { git = "https://github.com/pintaildb/pintaildb" }
```

## Server with Docker

The repository's `Dockerfile` builds an image of `pintaildb-server`:

```bash
docker build -t pintaildb-server .
```

## Check that it works

```bash
pintaildb -c "SELECT 42 AS answer"
```
