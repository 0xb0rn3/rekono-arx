# rekono-arx

The Rust source for the `rekono` community package. It builds a `rekono` binary that clones a
pinned, verified commit of upstream [Rekono](https://github.com/pablosnt/rekono) and drives its
`docker compose` stack. This repository carries no pentesting logic of its own; it is a thin,
fail-closed launcher.

**Registry status:** prepared for contribution to [arx-pub-db](https://github.com/thearxos/arx-pub-db).
The proposed `rekono` entry is separate from this repository and remains subject to community review.

## What it does

```sh
rekono install               # clone the pinned commit and verify HEAD exactly
rekono up [--workers N]      # docker compose up -d --scale executions-worker=N (default 5)
rekono status                # docker compose ps
rekono logs [service]        # docker compose logs -f [service]
rekono down                  # docker compose stop
rekono verify                # re-check the clone still matches the pinned commit
rekono uninstall [--purge]   # docker compose down [-v], then delete the clone
```

Run `rekono <command> --help` for the full flag list (`--verbose`, `--timeout`, `--dest`).

## Requirements

- `git`
- Docker, with the Compose plugin (`docker compose version` must succeed)
- A running Docker daemon

## Source pin

```text
upstream:    https://github.com/pablosnt/rekono
tag:         2.0.1
commit:      a6a4180236cc3ecd9a446906163aec304c3600d0
```

`rekono install` refuses to proceed if the clone doesn't land on that exact commit, and
`rekono verify` re-checks it on demand. This is the immutable source pin required by
arx-pub-db community entries.

**What this pin does not cover:** the `docker-compose.yml` at that upstream commit references
images by mutable tags (including `latest`), not by digest. Pinning the wrapper's source commit
does not pin those images. Review image provenance and digests before running the stack.
Digest-pinning the images remains a separate hardening task.

## Bumping the pin

1. Review the diff between the currently pinned commit and the new upstream tag/commit.
2. Update `REKONO_PINNED_TAG` and `REKONO_PINNED_COMMIT` in `src/config.rs`.
3. Update this section and the `verify` field of the `rekono` line in
   arx-pub-db's `community.db` to match.
4. Run `cargo test --locked` and `cargo build --release --locked`, then test install
   against a clean `--dest`.

## License

This wrapper is MIT licensed (see `LICENSE`). Rekono itself is GPL-3.0, by Pablo Santiago
Lopez; this repository neither vendors nor redistributes its source, it clones it at install time.
