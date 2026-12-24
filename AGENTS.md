# Guide for agents

- Read [docs/development.md](docs/development.md) first.
- Write everything in English: code, comments, documentation and commits. Commits follow Conventional Commits.
- The bridge and the client change together: a route has a client method, a test on both sides and its line in `docs/upstream-api.tsv`.
- `bridge/contract/events.ndjson` is the shape of the events. The tests of the bridge check it and the .NET tests read it.
- Never edit `proto/whatsapp.proto`, `docs/compatibility.md` or `docs/coverage.json` by hand.
- A bug fix comes with a test that fails without it. No warnings, and `dotnet format`, `cargo fmt` and `cargo clippy` clean.
- Never put real phone numbers, messages, tokens or session files in the repository. Use numbers such as 1 555 0100.
