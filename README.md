# SigmaOS-basename

`basename(1)`-compatible tool: print NAME with any leading directory
components removed; optionally strip a trailing SUFFIX.

```sh
basename NAME [SUFFIX]
```

- Multiple slashes and trailing slashes handled per POSIX rules.
- `--help` / `--version` supported.

Part of the SigmaOS multi-repository component ecosystem.

## Build & Test

```sh
cargo build
cargo test
```

## License

GPL-3.0-or-later — see [LICENSE](LICENSE).
