# Third-party code in the bridge

`whatsapp-bridge` links [whatsapp-rust](https://github.com/oxidezap/whatsapp-rust), under the MIT license, whose cryptography derives from code under BSD-3-Clause and whose protocol code has parts under Apache-2.0. It also links SQLite (public domain), Opus (BSD-3-Clause) and other Rust crates.

The `licenses` folder that comes with the bridge lists every crate and has its license. `scripts/collect-licenses.sh` makes it.
