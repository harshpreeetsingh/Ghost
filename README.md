# Ghost

Watch a folder and dispatch new files to a local program once they settle.

## Try it

Install Rust 1.89 or newer and run from the repository root.

```sh
cargo run -- ./inbox pdf /usr/bin/wc
```

Create the folder first. Ghost polls every two seconds and passes each stable matching path as a single argument without a shell. Existing files are eligible on first launch. Successful deliveries persist in ghost.sqlite by path, modification time and size. Handlers should be idempotent. Use a trusted folder and executable. Stop with Ctrl+C.

Only one watcher can use a working directory at a time. The OS releases the lock when Ghost exits. Leave ghost.sqlite.lock in place. Use separate working directories for independent queues. A crash after the handler finishes but before SQLite commits can still cause a retry.

## Development

Run `cargo test` for regression checks and `cargo run -- --help` for this guide. MIT licensed.

## Community

[Join the Discord](https://discord.gg/yzRuSd8bgT) for setup help, troubleshooting and ideas. Mention **Ghost** in **#app-support**. Use GitHub Issues for reproducible bugs and report security concerns privately.
