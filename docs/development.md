# Development

| Folder | |
| --- | --- |
| `src/WhatsAppRust.NET` | The .NET library |
| `bridge` | The Rust process that keeps a session, with a local HTTP API |
| `proto` | The WhatsApp messages, copied from whatsapp-rust. Do not edit |
| `tools/upstream-api` | Reads the API of whatsapp-rust and compares it with the inventory |
| `docs/upstream-api.tsv` | The inventory: each method and event, its status and its .NET name |

## Build and test

```bash
dotnet test --project tests/WhatsAppRust.NET.Tests
cd bridge && cargo test
```

Rust is only needed for the bridge, and `docker build --target linux --output artifacts bridge` (or `windows`) builds it without Rust. Set `WHATSAPP_BRIDGE` to its path to run the .NET tests that use the real one. No test reaches WhatsApp. The CI asks for 90% of the lines and 80% of the branches.

## Add something from whatsapp-rust

1. Add the route to the bridge, with a test, and the method to the client, with a test.
2. In `docs/upstream-api.tsv`, change the item to `complete` with the name of the method or event.
3. Write the pages again, with the source of the pinned version:

```bash
bash scripts/fetch-upstream.sh "$(bash scripts/pinned-upstream.sh)" artifacts/upstream
cargo run --manifest-path tools/upstream-api/Cargo.toml -- update artifacts/upstream docs
```

The statuses are `complete`, `pending` (not made yet) and `excluded` (only makes sense inside of the library). The CI fails when the inventory does not match whatsapp-rust or names a method that does not exist.

## Follow whatsapp-rust

The Upstream workflow runs every day. It compares the API of the pinned version with the newest one, moves the bridge to it and runs the tests. The issue "Follow whatsapp-rust" tells the result:

- It works: the issue has the link to open the pull request with the update. Merging it makes a release.
- Something the bridge uses changed, or the tests fail: the issue tells what, and the workflow turns red.

It does not merge by itself, because the code of the library runs with access to the accounts of who uses it.

## Releases

Every push to `main` that passes the checks is released when it has a commit that asks for it. Commits follow [Conventional Commits](https://www.conventionalcommits.org): `fix` raises the patch, `feat` the minor, and `!` the major (the minor, before 1.0). The others do not release.

To also publish on nuget.org, once:

1. On nuget.org, under Trusted Publishing, add a policy for this repository with the workflow `release.yml` and the environment `nuget`.
2. In the repository, set the variable `NUGET_USERNAME` to the nuget.org user.
