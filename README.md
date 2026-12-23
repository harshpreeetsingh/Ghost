# Ghost

Watch a folder and dispatch new files to a local program once they settle.

## Try it

Install stable Rust and run from the repository root.

```sh
cargo run -- ./inbox pdf /usr/bin/wc
```

Create the folder first. Ghost polls every two seconds and passes each stable matching path as a single argument without a shell. Existing files are eligible on first launch. Successful deliveries persist in ghost.sqlite by path, modification time and size. Handlers should be idempotent. Use a trusted folder and executable. Stop with Ctrl+C.

## Development

Run `cargo test` for regression checks and `cargo run -- --help` for this guide. MIT licensed.
