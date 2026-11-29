# SigmaOS-proton

**Proton/Steam Play integration for SigmaOS**

Part of the [SigmaOS](https://github.com/AaryanSinghChauhan09/Sigma) modular operating system ecosystem.

## Usage

```sh
usage: sigmaos-proton <command> [args]
commands:
  version add <id> <path>
  version default <id>
  versions
  game add <app-id> <name> <version-id>
  game get <app-id>
  games
```

## Development

```bash
cargo test
cargo build --release
```

## License

GPL-3.0-or-later

## See Also

Related SigmaOS **app-environment** repositories:

- [SigmaOS-crossover](../SigmaOS-crossover/README.md) — CrossOver application compatibility bottle manager for SigmaOS
- [SigmaOS-lutris](../SigmaOS-lutris/README.md) — Lutris game launcher management for SigmaOS
- [SigmaOS-raven](../SigmaOS-raven/README.md) — Raven sandboxed application environment for SigmaOS
- [SigmaOS-virtualbox](../SigmaOS-virtualbox/README.md) — VirtualBox VM lifecycle management for SigmaOS
- [SigmaOS-winboat](../SigmaOS-winboat/README.md) — WinBoat Windows application container runtime for SigmaOS
